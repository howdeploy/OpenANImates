//! Only VR turns can opt into the offline GigaAM CLI. Ordinary speech uses the saved provider.
use super::{Chat, Duration, Input, Instant, Job, Speech, SttEngine};
use std::os::windows::process::CommandExt;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(in crate::ui) enum Mic {
    #[default]
    Off,
    Starting,
    Recording([f32; 5]),
    Processing,
    Sent,
    Retry,
}

#[derive(Default)]
pub(super) struct VrInput {
    pub game: bool,
    pub held: bool,
    pub capture: bool,
    blocked_until_release: bool,
    flash: Option<(Instant, Mic)>,
}

impl VrInput {
    pub(super) fn flash(&mut self, state: Mic) {
        if self.capture {
            self.flash = Some((
                Instant::now()
                    + Duration::from_millis(if state == Mic::Retry { 1800 } else { 800 }),
                state,
            ));
        }
    }
    fn gate(&mut self, signal: Option<bool>, busy: bool) -> bool {
        if signal != Some(true) {
            self.blocked_until_release = false;
            return false;
        }
        if busy {
            self.blocked_until_release = true;
        }
        !self.blocked_until_release
    }
}

fn duration_ms(audio: &crate::voice::Wav) -> u64 {
    audio.samples.len() as u64 * 1000 / (audio.rate as u64 * audio.channels as u64)
}

impl Speech {
    pub fn vr_input(&mut self, game: bool, signal: Option<bool>, chat: &mut Chat) {
        self.vr.game = game;
        if self.vr.held && signal.is_none() && self.vr.capture && self.recording() {
            self.cancel(chat);
            self.vr.capture = false;
        }
        let busy = matches!(self.input, Input::Recognize(_))
            || (!self.vr.held && matches!(self.input, Input::Capture(_)));
        let held = self.vr.gate(signal, busy);
        self.vr.held = game && held && !self.hands_free;
    }

    pub(in crate::ui) fn vr_mic(&self) -> Mic {
        if !self.vr.game || !self.vr.capture {
            return Mic::Off;
        }
        match self.input {
            Input::Waiting => Mic::Starting,
            Input::Capture(_) if self.vr.held => Mic::Recording(std::array::from_fn(|i| {
                f32::from_bits(self.meter[i].load(std::sync::atomic::Ordering::Relaxed))
                    .sqrt()
                    .clamp(0., 1.)
            })),
            Input::Capture(_) | Input::Recognize(_) => Mic::Processing,
            Input::Idle => self
                .vr
                .flash
                .filter(|(until, _)| *until > Instant::now())
                .map_or(Mic::Off, |(_, state)| state),
        }
    }

    pub(super) fn transcribe_vr(&mut self, wav: Vec<u8>) -> Result<Option<Job<String>>, String> {
        if self.vr.capture {
            let parsed = crate::voice::Wav::parse(&wav)?;
            let ms = duration_ms(&parsed);
            eprintln!("[speech] VR capture duration {ms} ms");
            if ms < 150 {
                self.vr.flash(Mic::Retry);
                return Ok(None);
            }
            if self.settings.stt_engine == SttEngine::Gigaam {
                if let Some(exe) = std::env::var_os("OPENANIMATES_VR_GIGASTT")
                    .map(std::path::PathBuf::from)
                    .filter(|p| p.is_absolute() && p.is_file())
                {
                    return Job::start(async move {
                        let pcm = parsed.to_mono_16k()?;
                        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
                        let file = dir.path().join("capture.wav");
                        let transcript = dir.path().join("transcript.txt");
                        std::fs::write(&file, pcm).map_err(|e| e.to_string())?;
                        let result = std::process::Command::new(exe)
                            .args(["transcribe", "--offline", "--format", "txt", "--output"])
                            .arg(&transcript)
                            .arg(file)
                            .creation_flags(0x08000000)
                            .output()
                            .map_err(|e| e.to_string())?;
                        if !result.status.success() {
                            return Err("GigaAM failed to transcribe audio".into());
                        }
                        let text = std::fs::read_to_string(transcript)
                            .map_err(|e| e.to_string())?
                            .trim()
                            .to_owned();
                        if text.is_empty() {
                            return Err("Нет распознанной речи".into());
                        }
                        Ok(text)
                    })
                    .map(Some);
                }
            }
        }
        self.settings.transcribe(wav).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires offline gigastt.exe and a synthetic speech sample"]
    fn vr_offline_speech_roundtrip() {
        let path = std::env::var_os("OPENANIMATES_TEST_SPEECH").expect("test WAV");
        let exe = std::env::var_os("OPENANIMATES_VR_GIGASTT").expect("local CLI");
        assert!(std::path::Path::new(&exe).is_absolute() && std::path::Path::new(&exe).is_file());
        let mut s = Speech::default();
        s.vr.capture = true;
        s.settings.stt_engine = SttEngine::Gigaam;
        let job = s
            .transcribe_vr(std::fs::read(path).unwrap())
            .unwrap()
            .unwrap();
        let text = job.wait().unwrap().to_lowercase();
        assert!(text.contains("проверк") && text.contains("голос"));
    }
    #[test]
    fn vr_busy_press_requires_fresh_edge() {
        let mut v = VrInput::default();
        assert!(!v.gate(Some(true), true));
        assert!(!v.gate(Some(true), false));
        assert!(!v.gate(Some(false), false));
        assert!(v.gate(Some(true), false));
    }
    #[test]
    fn vr_short_capture_is_not_submitted() {
        let mut s = Speech::default();
        s.vr.game = true;
        s.vr.capture = true;
        for rate in [16000, 44100, 48000] {
            let wav = crate::voice::Wav::encode_mono(rate, &vec![400; rate as usize / 10]).unwrap();
            assert!(s.transcribe_vr(wav).unwrap().is_none());
            assert_eq!(s.vr_mic(), Mic::Retry);
        }
    }
}
