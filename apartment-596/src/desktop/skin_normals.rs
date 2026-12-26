//! Skin normals in parallel with positions and cloth. Each batch owns only
//! immutable inputs for one pose, and the renderer always consumes that pose.
use super::{Primitive, Weights};
use glam::{Mat3, Mat4, Vec3};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, OnceLock};

pub(super) fn inverse_normal(a: Mat3) -> Mat3 {
    if a.determinant().abs() > 1e-12 { a.inverse().transpose() } else { Mat3::ZERO }
}

pub(super) fn palettes(poses: &[Vec<Mat4>]) -> Vec<Arc<[Mat3]>> {
    poses.iter().map(|skin| {
        skin.iter().map(|&m| inverse_normal(Mat3::from_mat4(m))).collect()
    }).collect()
}

struct Job {
    group: usize,
    normals: Arc<[Vec3]>,
    morphs: Vec<(Arc<[Vec3]>, f32)>,
    joints: Option<Arc<[Mat3]>>,
    rigid: Mat3,
    primary: Weights,
    extra: Weights,
}

impl Job {
    fn run(&self) -> Vec<Vec3> {
        self.normals.iter().enumerate().map(|(i, &n)| {
            let n = self.morphs.iter().fold(n, |n, (delta, w)| n + delta[i] * *w);
            let Some(matrices) = &self.joints else { return (self.rigid * n).normalize_or_zero() };
            let (j, w) = self.primary[i];
            if self.extra.is_empty() && w[0] == 1. {
                return (matrices[j[0] as usize] * n).normalize_or_zero();
            }
            let mut out = Vec3::ZERO;
            for &(j, w) in std::iter::once(&self.primary[i]).chain(self.extra.get(i)) {
                for k in 0..4 {
                    if w[k] > 0. {
                        out += (matrices[j[k] as usize] * n) * w[k];
                    }
                }
            }
            out.normalize_or_zero()
        }).collect()
    }
}

type Output = (usize, Vec<Vec3>);
type Batch = (Vec<Job>, mpsc::Sender<Output>);

fn worker() -> Option<&'static mpsc::SyncSender<Batch>> {
    static WORKER: OnceLock<Option<mpsc::SyncSender<Batch>>> = OnceLock::new();
    WORKER.get_or_init(|| {
        if std::thread::available_parallelism().ok()?.get() < 2 { return None; }
        let (send, receive) = mpsc::sync_channel::<Batch>(1);
        std::thread::Builder::new().name("avatar-normals".into()).spawn(move || {
            while let Ok((jobs, result)) = receive.recv() {
                for job in jobs {
                    if result.send((job.group, job.run())).is_err() { break; }
                }
            }
        }).ok()?;
        Some(send)
    }).as_ref()
}

pub(super) struct Frame<'a> {
    palettes: &'a [Arc<[Mat3]>],
    weights: &'a [Vec<f32>],
    world: &'a [Mat4],
    ready: HashMap<usize, Vec<Vec3>>,
    pending: Option<mpsc::Receiver<Output>>,
}

impl<'a> Frame<'a> {
    pub fn start(parts: impl Iterator<Item = &'a Primitive>, palettes: &'a [Arc<[Mat3]>],
        weights: &'a [Vec<f32>], world: &'a [Mat4]) -> Self {
        let mut frame = Self { palettes, weights, world, ready: HashMap::new(), pending: None };
        let mut seen = HashSet::new();
        let groups: Vec<_> = parts.filter(|p| !p.normals.is_empty() && seen.insert(p.normal_group)).collect();
        if groups.iter().map(|p| p.normals.len()).sum::<usize>() >= 8192 {
            if let Some(worker) = worker() {
                let (send, receive) = mpsc::channel();
                let jobs = groups.into_iter().map(|p| frame.job(p)).collect();
                if worker.try_send((jobs, send)).is_ok() { frame.pending = Some(receive); }
            }
        }
        frame
    }

    fn job(&self, part: &Primitive) -> Job {
        let morphs = part.normal_morphs.iter().zip(&self.weights[part.node])
            .filter(|(d, w)| !d.is_empty() && **w != 0.)
            .map(|(d, &w)| (d.clone(), w)).collect();
        Job {
            group: part.normal_group, normals: part.normals.clone(), morphs,
            joints: part.skin.map(|s| self.palettes[s].clone()),
            rigid: if part.skin.is_some() { Mat3::IDENTITY }
                else { inverse_normal(Mat3::from_mat4(self.world[part.node])) },
            primary: part.influences.clone(), extra: part.extra_influences.clone(),
        }
    }

    pub fn get(&mut self, part: &Primitive) -> &[Vec3] {
        if part.normals.is_empty() { return &[]; }
        let id = part.normal_group;
        while !self.ready.contains_key(&id) {
            if let Some((group, normals)) = self.pending.as_ref().and_then(|rx| rx.recv().ok()) {
                self.ready.insert(group, normals);
            } else {
                // Small meshes, single-core targets and a missing worker run inline.
                self.pending = None;
                let normals = self.job(part).run();
                self.ready.insert(id, normals);
            }
        }
        debug_assert_eq!(self.ready[&id].len(), part.normals.len());
        &self.ready[&id]
    }
}
