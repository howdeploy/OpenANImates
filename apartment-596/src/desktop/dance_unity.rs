use super::{Motion, Track, MAX_AUDIO};
use glam::{Quat, Vec3};
use std::{collections::BTreeMap, path::Path};
use unity_rs_core::{animation_clip::{AnimationClip, AnimationClipReadLimits}, studio::Studio};

#[path = "dance_generic.rs"]
mod generic;
pub(in crate::ui) use generic::UnityMap;

const SAMPLE_LIMIT: usize = 8_000_000;
const MUSCLE_BASE: u32 = 42;

pub(super) fn open(
    path: &Path, clip_id: Option<i64>, audio_id: Option<i64>, embedded_audio: bool,
    map: &UnityMap,
) -> Result<(Motion, Option<crate::voice::Wav>), String> {
    let bundle = crate::package_bundle::open(path)?;
    let slug = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let motion = select(&bundle, &slug, clip_id.or(map.clip_id), map, false)?;
    let mut sound = None;
    if embedded_audio {
        let object = bundle.objects()
            .filter(|o| o.class_id() == 83 && audio_id.is_none_or(|id| o.path_id() == id))
            .filter_map(|o| {
                let audio = o.read_audio_clip(Default::default()).ok()?;
                let duration = o.read_type_tree_json(false, 1024 * 1024).ok()
                    .and_then(|json| serde_json::from_slice::<serde_json::Value>(&json).ok())
                    .and_then(|tree| tree["m_Length"].as_f64());
                Some((audio, duration))
            })
            .max_by(|(a, a_duration), (b, b_duration)| {
                a_duration.unwrap_or(0.).total_cmp(&b_duration.unwrap_or(0.))
                    .then_with(|| a.payload.len().cmp(&b.payload.len()))
            });
        if let Some((audio, _)) = object {
            let codec = audio.direct_wav.ok_or("Этот формат звука требует отдельного файла WAV в каталоге")?;
            let mut bytes = Vec::new();
            unity_rs_core::audio::write_direct_wav(&audio.payload, codec, MAX_AUDIO as u64, &mut bytes)
                .map_err(|e| e.to_string())?;
            sound = Some(crate::voice::Wav::parse_limited(&bytes, MAX_AUDIO)?);
        } else if audio_id.is_some() || bundle.objects().any(|o| o.class_id() == 83) {
            return Err("Звук танца не удалось прочитать".into());
        }
    }
    Ok((motion, sound))
}

#[cfg(feature = "desktop")]
pub(super) fn from_bytes(data: Vec<u8>, map: &UnityMap) -> Result<Motion, String> {
    // Load only the bounded region supplied by the interaction directory.
    // No adjacent files, scripts, event callbacks or embedded audio.
    let mut options = unity_rs_core::loader::AssetLoadOptions::default();
    let limits = &mut options.limits;
    limits.maximum_nesting_depth = 4;
    limits.maximum_discovered_files = 32;
    limits.maximum_expanded_bytes = 32 * 1024 * 1024;
    limits.maximum_single_entry_bytes = 16 * 1024 * 1024;
    limits.maximum_reference_index_entries = 32768;
    limits.maximum_object_metadata_entries = 32768;
    limits.maximum_object_metadata_index_bytes = 8 * 1024 * 1024;
    let region = unity_rs_core::source::Region::from_bytes(data);
    let bundle = Studio::open_region_with_options("motion.bundle", region, options)
        .map_err(|e| e.to_string())?;
    select(&bundle, "", map.clip_id, map, true)
}

fn select(bundle: &Studio, slug: &str, id: Option<i64>, map: &UnityMap, limited: bool)
    -> Result<Motion, String>
{
    let limits = if limited {
        AnimationClipReadLimits {
            maximum_curves: 4096,
            maximum_string_bytes: 4096,
            maximum_total_string_bytes: 1024 * 1024,
            maximum_total_keyframes: 256_000,
            maximum_total_allocation_bytes: 32 * 1024 * 1024,
            maximum_streamed_words: 2_000_000,
            maximum_total_sample_values: 2_000_000,
            ..Default::default()
        }
    } else { Default::default() };
    let mut winner = None;
    let mut best = None;
    let mut error = None;
    for object in bundle.objects().filter(|o| o.class_id() == 74 && id.is_none_or(|i| o.path_id() == i))
        .take(if limited { 32 } else { usize::MAX })
    {
        let clip = match object.read_animation_clip(limits) {
            Ok(clip) => clip,
            Err(e) => { error = Some(e.to_string()); continue; }
        };
        let bindings = &clip.binding_constant.generic_bindings;
        let muscles = MUSCLE_BASE..MUSCLE_BASE + super::humanoid::MUSCLES as u32;
        let human = bindings.iter().any(|b| b.type_id == 95 && b.custom_type == 8 && muscles.contains(&b.attribute));
        let packed = bindings.iter().filter(|b| b.type_id == 4 && matches!(b.attribute, 1 | 2 | 4)).count();
        let raw = clip.rotation_curves.len() + clip.euler_curves.len() + clip.position_curves.len();
        let name = clip.name.to_lowercase();
        if !human && packed + raw == 0 {
            if !clip.compressed_rotation_curves.is_empty() {
                error = Some("CompressedRotationCurve requires export as uncompressed Transform curves".into());
            }
            continue;
        }
        // A camera Transform can have the package's exact name alongside the dancer.
        let rank = (human, !name.is_empty() && name == slug, name.ends_with("_dance"),
                    !name.contains("camera"), packed.max(raw));
        if best.is_none_or(|prev| rank > prev) {
            best = Some(rank);
            winner = Some((clip, human, packed, raw));
        }
    }
    let (clip, human, packed, raw) = winner.ok_or_else(|| error.unwrap_or_else(||
        "Не найден подходящий клип Unity Humanoid или Generic Transform".to_owned()))?;
    let skeleton = if human { None } else {
        let rig = generic::Skeleton::read(bundle, &clip, map)?;
        if raw > 0 && (packed == 0 || clip.muscle_clip.is_none()) {
            return generic::raw(clip, rig, map.root_motion);
        }
        Some(rig)
    };
    decode(clip, skeleton, map, limited)
}

struct Curves {
    streamed: Vec<Vec<(f32, [f32; 4])>>,
    dense: Vec<f32>,
    stride: usize,
    begin: f32,
    rate: f32,
    constants: Vec<f32>,
}

impl Curves {
    fn quaternion(&self, index: usize, time: f32) -> Quat {
        if let Some(col) = index.checked_sub(self.streamed.len()).filter(|c| *c + 4 <= self.stride) {
            let end = self.dense.len() / self.stride - 1;
            let frame = ((time - self.begin) * self.rate).clamp(0., end as f32);
            let read = |f: usize| Quat::from_slice(&self.dense[f * self.stride + col..]);
            let a = read(frame as usize);
            let b = read((frame as usize + 1).min(end));
            // An exported q and -q represent the same endpoint. Component
            // interpolation through zero loses a complete frame here.
            if a.length_squared() > 1e-8 && b.length_squared() > 1e-8
                && a.length_squared().is_finite() && b.length_squared().is_finite() {
                return a.normalize().slerp(b.normalize(), frame.fract());
            }
        }
        Quat::from_array(std::array::from_fn(|i| self.at(index + i, time)))
    }

    fn at(&self, index: usize, time: f32) -> f32 {
        if let Some(keys) = self.streamed.get(index) {
            let key = keys.partition_point(|(t, _)| *t <= time).saturating_sub(1);
            let Some(&(t, [a, b, c, d])) = keys.get(key) else { return 0. };
            let dt = if t < -1e20 || key + 1 == keys.len() { 0. } else { (time - t).max(0.) };
            return ((a * dt + b) * dt + c) * dt + d;
        }
        let index = index - self.streamed.len();
        if index < self.stride {
            let end = self.dense.len() / self.stride - 1;
            let frame = ((time - self.begin) * self.rate).clamp(0., end as f32);
            let lower = frame.floor() as usize;
            let a = self.dense[lower * self.stride + index];
            let b = self.dense[(lower + 1).min(end) * self.stride + index];
            return a + (b - a) * frame.fract();
        }
        self.constants.get(index - self.stride).copied().unwrap_or(0.)
    }
}

fn decode(source: AnimationClip, skeleton: Option<generic::Skeleton>, map: &UnityMap, limited: bool)
    -> Result<Motion, String>
{
    let segment = source.muscle_clip.ok_or("Нет данных движения")?;
    let duration = segment.stop_time - segment.start_time;
    if !(0.01..=3600.).contains(&duration) || !(1.0..=240.).contains(&source.sample_rate) {
        return Err("Некорректная длительность или частота танца".into());
    }
    let rate = source.sample_rate.min(60.);
    let times = (0..=(duration * rate).ceil() as usize)
        .map(|i| (i as f32 / rate).min(duration)).collect::<Vec<_>>();
    if times.len() > 32_000 || times.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("Слишком много кадров или повтор времени".into());
    }
    let clip = segment.clip;
    if clip.acl.is_some() {
        return Err("Этот пакет использует неподдерживаемое сжатие ACL".into());
    }
    if clip.streamed.curve_count > 4096 || clip.dense.curve_count > 4096 {
        return Err("Слишком много кривых в танце".into());
    }
    let mut streamed = vec![Vec::new(); clip.streamed.curve_count as usize];
    let words = clip.streamed.data.read_values(SAMPLE_LIMIT).map_err(|e| e.to_string())?;
    let mut at = 0;
    while let Some(header) = words.get(at..at + 2) {
        let time = f32::from_bits(header[0]);
        let count = header[1] as usize;
        at += 2;
        let end = count.checked_mul(5).and_then(|n| at.checked_add(n)).ok_or("Размер кадра движения переполнен")?;
        let frame = words.get(at..end).ok_or("Кадр движения оборван")?;
        if time.is_finite() && time < 1e20 {
            for key in frame.chunks_exact(5) {
                let channel = streamed.get_mut(key[0] as usize).ok_or("Неверный индекс кривой")?;
                if channel.last().is_some_and(|(t, _)| *t >= time) {
                    return Err("Нарушен порядок ключей движения".into());
                }
                channel.push((time, [key[1], key[2], key[3], key[4]].map(f32::from_bits)));
            }
        }
        at = end;
    }
    if at != words.len() {
        return Err("Заголовок кадра движения оборван".into());
    }
    let dense = clip.dense.samples.read_values(SAMPLE_LIMIT).map_err(|e| e.to_string())?;
    let constants = clip.constant.values.read_values(4096).map_err(|e| e.to_string())?;
    let stride = clip.dense.curve_count as usize;
    if (stride != 0 && (clip.dense.frame_count == 0 || !clip.dense.sample_rate().is_finite() || clip.dense.sample_rate() <= 0.
        || !clip.dense.begin_time().is_finite())) || stride.checked_mul(clip.dense.frame_count) != Some(dense.len()) {
        return Err("Неверные размеры плотных кривых движения".into());
    }
    let curves = Curves { streamed, dense, stride, begin: clip.dense.begin_time(), rate: clip.dense.sample_rate(), constants };
    let mut column = 0usize;
    let mut humanoid = BTreeMap::new();
    let mut transforms = Vec::new();
    let mut expression = BTreeMap::<&str, Vec<(usize, f32)>>::new();
    for binding in source.binding_constant.generic_bindings {
        if skeleton.is_some() && binding.type_id == 4 && matches!(binding.attribute, 1 | 2 | 4) {
            transforms.push((binding.path, binding.attribute, column));
        }
        if binding.type_id == 95 && binding.custom_type == 8 {
            humanoid.insert(binding.attribute, column);
        }
        if binding.type_id == 137 && binding.custom_type == 20 {
            if let Some((name, scale)) = face_channel(binding.attribute) {
                expression.entry(name).or_default().push((column, scale));
            }
        }
        column += if binding.type_id == 4 {
            match binding.attribute { 1 | 3 | 4 => 3, 2 => 4, _ => 1 }
        } else { 1 };
    }
    if column != curves.streamed.len() + stride + curves.constants.len() {
        return Err("Размер таблицы дорожек не совпадает с движением".into());
    }
    if (limited || skeleton.is_some()) && times.len().saturating_mul(column) >
        (if limited { 2_000_000 } else { SAMPLE_LIMIT }) {
        return Err("Слишком много отсчётов движения".into());
    }
    let mut motion = Motion { version: 1, duration, root_motion: map.root_motion, ..Default::default() };
    if let Some(mut rig) = skeleton {
        let reference = if segment.reference_pose.count == column {
            segment.reference_pose.read_values(column).map_err(|e| e.to_string())?
        } else { Vec::new() };
        for (hash, attr, col) in transforms {
            let at = |t: f32| segment.start_time + t;
            let vector = |t| Vec3::new(curves.at(col, at(t)), curves.at(col+1, at(t)), curves.at(col+2, at(t)));
            let bind = reference.get(col..col+3).map(Vec3::from_slice);
            match attr {
                1 => rig.translation(&mut motion, hash, bind, times.clone(),
                        times.iter().copied().map(vector).collect())?,
                2 => {
                    let rest = reference.get(col..col+4).map(Quat::from_slice)
                        .filter(|q| q.length_squared() > 1e-8);
                    rig.rotation(&mut motion, hash, rest, times.clone(),
                        times.iter().map(|&t| curves.quaternion(col, at(t))).collect())?;
                }
                _ => rig.rotation(&mut motion, hash, bind.map(generic::euler), times.clone(),
                        times.iter().map(|&t| generic::euler(vector(t))).collect())?,
            }
        }
        // Some Generic imports have already extracted MotionT / MotionQ
        // onto the Animator. Never integrate these on top of a root curve.
        if source.has_motion_float_curves==Some(true) && rig.uses_animator_root() {
            let component=|id:u32,t:f32|humanoid.get(&id)
                .map_or(0.,|&i|curves.at(i,segment.start_time+t));
            if motion.root_translation.is_none() && (0..3).any(|i|humanoid.contains_key(&i)) {
                let keys=times.iter().map(|&t|Vec3::new(component(0,t),component(1,t),component(2,t))).collect();
                rig.translation(&mut motion,0,None,times.clone(),keys)?;
            }
            if motion.root_rotation.is_none() && (3..7).all(|i|humanoid.contains_key(&i)) {
                let keys=times.iter().map(|&t|Quat::from_xyzw(
                    component(3,t),component(4,t),component(5,t),component(6,t))).collect();
                rig.rotation(&mut motion,0,None,times.clone(),keys)?;
            }
        }
        rig.finish(&mut motion);
    } else {
        motion.foot_ik = map.foot_ik.unwrap_or(0.);
        let mut poses = humanoid_poses(&curves, &humanoid, &times, segment.start_time);
        if !limited {
            stabilize_dance(&curves, &humanoid, &times, segment.start_time, &mut poses);
        }
        motion.human = Some((times.clone(), poses));
    }
    motion.expressions = expression.into_iter().map(|(name, channels)| {
        let values = times.iter().map(|&time| channels.iter()
            .map(|&(index, scale)| (curves.at(index, segment.start_time + time) * 0.01).clamp(0., 1.) * scale)
            .fold(0., f32::max).clamp(0., 1.)).collect();
        (name.to_owned(), Track { times: times.clone(), values, step: false })
    }).collect();
    Ok(motion)
}

fn humanoid_poses(curves: &Curves, humanoid: &BTreeMap<u32, usize>, times: &[f32], start: f32)
    -> Vec<super::humanoid::Pose>
{
    let value = |attribute, time| humanoid.get(&attribute)
        .map_or(0., |&index| curves.at(index, start + time));
    // Muscles and the body's centre of mass stay as the clip has them: the skeleton of the
    // model that dances decides what they mean for its bones.
    // Unity Humanoid eye/jaw muscles (15..20) are intentionally omitted here, matching AniDanceFace:
    // muscle 19 is `Jaw Close` (+1 = closed), and retargeted MMD eye muscles carry large DC offsets
    // that otherwise roll the pupils upward and force the jaw bone wide open on top of blendshapes.
    let whole = (10..14).all(|id| humanoid.contains_key(&id));
    let packed = humanoid.get(&10).copied().filter(|&base|
        (0..4).all(|i| humanoid.get(&(10 + i)) == Some(&(base + i as usize))));
    times.iter().map(|&t| super::humanoid::Pose {
        muscles: std::array::from_fn(|muscle| value(MUSCLE_BASE + muscle as u32, t)),
        root: if humanoid.contains_key(&8) { Vec3::new(value(7, t), value(8, t), value(9, t)) } else { Vec3::Y },
        clearance: None,
        turn: if whole {
            let turn = packed.map_or_else(
                || Quat::from_xyzw(value(10, t), value(11, t), value(12, t), value(13, t)),
                |index| curves.quaternion(index, start + t),
            );
            if turn.length_squared() > 1e-8 { turn.normalize() } else { Quat::IDENTITY }
        } else {
            Quat::IDENTITY
        },
    }).collect()
}

fn stabilize_dance(curves: &Curves, channels: &BTreeMap<u32, usize>, times: &[f32], start: f32,
                   poses: &mut [super::humanoid::Pose]) {
    // Unity stores both foot goals relative to the rotating body. Their shared
    // height cancels the source shoes' offset, even when frame zero is a squat.
    if [8, 14, 15, 16, 21, 22, 23].iter().all(|i| channels.contains_key(i)) {
        let mut heights = Vec::with_capacity(poses.len());
        for (pose, &time) in poses.iter_mut().zip(times) {
            let at = |i: u32| curves.at(channels[&i], start + time);
            let goal = |i| Vec3::new(at(i), at(i+1), at(i+2));
            let (left, right) = (goal(14), goal(21));
            if !left.is_finite() || !right.is_finite() || left == Vec3::ZERO || right == Vec3::ZERO {
                continue;
            }
            let height = pose.root.y + (pose.turn * left).y.min((pose.turn * right).y);
            if height.is_finite() {
                pose.clearance = Some(height);
                heights.push(height);
            }
        }
        let index = heights.len() / 3;
        if !heights.is_empty() {
            let floor = *heights.select_nth_unstable_by(index, f32::total_cmp).1;
            for h in poses.iter_mut().filter_map(|p| p.clearance.as_mut()) {
                let gap = (*h - floor).max(0.);
                // Ignore toe roll and capture noise, then ease into actual airtime.
                let t = ((gap - 0.022) / 0.055).clamp(0., 1.);
                *h = gap * t * t * (3. - 2. * t);
            }
        }
    }

    // Spread hard edits over neighbouring frames without delaying ordinary
    // steps or changing the audio clock. Bound both directions to avoid lag.
    let mut forward = Vec::with_capacity(poses.len());
    forward.push(poses[0].root);
    for i in 1..poses.len() {
        let last = forward[i-1];
        forward.push(last + (poses[i].root - last).clamp_length_max(3.5 * (times[i] - times[i-1])));
    }
    let mut next = poses[poses.len()-1].root;
    for i in (0..poses.len()).rev() {
        if i+1 < poses.len() {
            next += (poses[i].root - next).clamp_length_max(3.5 * (times[i+1] - times[i]));
        }
        poses[i].root = forward[i].lerp(next, 0.5);
    }
}

fn face_channel(crc: u32) -> Option<(&'static str, f32)> {
    const NAMES: &[(&str, f32, &[&str])] = &[
        ("blink", 1.0, &["まばたき", "Blink", "blink", "はぅ"]),
        ("blinkLeft", 1.0, &["ウィンク", "ｳｨﾝｸ", "ｳｨﾝｸ２", "ウィンク２", "eyeBlinkLeft"]),
        ("blinkRight", 1.0, &["ウィンク右", "ｳｨﾝｸ右", "ｳｨﾝｸ２右", "ウィンク２右", "eyeBlinkRight"]),
        ("smilingEyes", 0.85, &["笑い", "なごみ", "ｷﾘｯ"]),
        ("happy", 0.85, &["にこり", "にっこり", "にやり", "にやり２", "口角上げ"]),
        ("angry", 0.85, &["怒り", "真面目"]),
        ("sad", 0.85, &["困る", "口角下げ"]),
        ("surprised", 0.85, &["びっくり"]),
        ("narrowEyes", 0.60, &["ジト目", "じと目"]),
        ("pupilSmall", 0.85, &["瞳小"]),
        ("pupilLarge", 0.85, &["瞳大"]),
        ("tongueOut", 0.80, &["ぺろっ", "てへぺろ"]),
        // Match AniDanceFace.cs mouth scaling so singing shapes stay proportional without jaw hyper-extension.
        ("aa", 0.68, &["あ", "あ２", "A", "ワ", "▲"]),
        ("ih", 0.78, &["い", "I"]),
        ("ou", 0.75, &["う", "U"]),
        ("ee", 0.60, &["え", "えー", "E"]),
        ("oh", 0.78, &["お", "O"]),
    ];
    NAMES.iter().find_map(|&(semantic, scale, aliases)| {
        aliases.iter().any(|a| super::path_hash(a) == crc).then_some((semantic, scale))
    })
}
