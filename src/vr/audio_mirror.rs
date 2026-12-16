//! Copy already mixed stereo frames. The second WASAPI clock consumes a
//! bounded FIFO independently and never advances the music or speech cursor.
use super::{Mode, OUTPUT};
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SampleFormat, SizedSample,
};
use std::{collections::VecDeque, sync::mpsc, time::Duration};

struct Queue {
    frames: VecDeque<[f32; 2]>,
    phase: f64,
    rate: u32,
    started: bool,
    done: bool,
}
impl Queue {
    fn new(rate: u32) -> Self {
        Self {
            frames: VecDeque::with_capacity((rate / 8).max(2048) as usize),
            phase: 0.,
            rate,
            started: false,
            done: false,
        }
    }
    fn push<T: SizedSample>(&mut self, data: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        for frame in data.chunks_exact(channels) {
            if self.frames.len() == self.frames.capacity() {
                self.frames.pop_front();
            }
            self.frames.push_back([
                cpal::Sample::from_sample(frame[0]),
                cpal::Sample::from_sample(frame[1.min(channels - 1)]),
            ]);
        }
    }
    fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        out: &mut [T],
        channels: usize,
        rate: u32,
    ) {
        let target = (self.rate / 50) as usize;
        if !self.started && !self.done && self.frames.len() < target {
            return;
        }
        self.started = true;
        let drift = (self.frames.len() as f64 / target.max(1) as f64 - 1.).clamp(-1., 1.);
        let step = self.rate as f64 / rate as f64 * (1. + 0.002 * drift);
        for dst in out.chunks_exact_mut(channels) {
            let Some(&a) = self.frames.front() else {
                self.phase = 0.;
                self.started = false;
                break;
            };
            let b = self.frames.get(1).copied().unwrap_or(a);
            let sample = |i: usize| a[i] + (b[i] - a[i]) * self.phase as f32;
            dst[0] = T::from_sample(if channels == 1 {
                (sample(0) + sample(1)) * 0.5
            } else {
                sample(0)
            });
            if channels > 1 {
                dst[1] = T::from_sample(sample(1));
            }
            self.phase += step;
            while self.phase >= 1. {
                self.frames.pop_front();
                self.phase -= 1.;
            }
        }
    }
}
type Block = ([[f32; 2]; 256], usize);
pub(in crate::ui) struct Mirror(mpsc::SyncSender<Block>);
impl Mirror {
    pub(in crate::ui) fn new(primary: &cpal::Device, rate: u32) -> Option<Self> {
        let route = OUTPUT.read().ok()?;
        if route.mode != Mode::Both || route.headset.is_none() {
            return None;
        }
        drop(route);
        let pc = cpal::default_host().default_output_device()?;
        if pc.name().ok()? == primary.name().ok()? {
            return None;
        }
        Self::to_device(pc, rate)
    }
    pub(super) fn to_device(pc: cpal::Device, rate: u32) -> Option<Self> {
        let (tx, rx) = mpsc::sync_channel(24);
        std::thread::Builder::new()
            .name("VR audio mirror".into())
            .spawn(move || {
                if let Err(e) = run(pc, rate, rx) {
                    eprintln!("VR audio mirror: {e}");
                }
            })
            .ok()?;
        Some(Self(tx))
    }
    pub(in crate::ui) fn send<T: SizedSample>(&self, data: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        for chunk in data.chunks(256 * channels) {
            let mut frames = [[0.; 2]; 256];
            for (dst, src) in frames.iter_mut().zip(chunk.chunks_exact(channels)) {
                *dst = [
                    cpal::Sample::from_sample(src[0]),
                    cpal::Sample::from_sample(src[1.min(channels - 1)]),
                ];
            }
            if self.0.try_send((frames, chunk.len() / channels)).is_err() {
                break;
            }
        }
    }
}
fn run(
    pc: cpal::Device,
    rate: u32,
    rx: mpsc::Receiver<Block>,
) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = pc.default_output_config()?;
    let (tx, end) = mpsc::channel();
    let stream = match cfg.sample_format() {
        SampleFormat::F32 => build::<f32>(&pc, cfg.config(), rate, rx, tx),
        SampleFormat::I16 => build::<i16>(&pc, cfg.config(), rate, rx, tx),
        SampleFormat::I32 => build::<i32>(&pc, cfg.config(), rate, rx, tx),
        SampleFormat::U16 => build::<u16>(&pc, cfg.config(), rate, rx, tx),
        other => return Err(format!("unsupported PC audio format {other:?}").into()),
    }?;
    stream.play()?;
    end.recv()??;
    std::thread::sleep(Duration::from_millis(40));
    Ok(())
}
fn build<T: SizedSample + FromSample<f32>>(
    dev: &cpal::Device,
    cfg: cpal::StreamConfig,
    rate: u32,
    rx: mpsc::Receiver<Block>,
    tx: mpsc::Sender<Result<(), cpal::StreamError>>,
) -> Result<cpal::Stream, cpal::BuildStreamError> {
    let err = tx.clone();
    let mut finished = false;
    let mut q = Queue::new(rate);
    dev.build_output_stream(
        &cfg,
        move |out: &mut [T], _| {
            out.fill(T::from_sample(0.));
            for _ in 0..24 {
                match rx.try_recv() {
                    Ok((data, count)) => q.push(data[..count].as_flattened(), 2),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        q.done = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            q.render(out, cfg.channels as usize, cfg.sample_rate.0);
            if q.done && q.frames.is_empty() && !finished {
                finished = true;
                let _ = tx.send(Ok(()));
            }
        },
        move |e| {
            let _ = err.send(Err(e));
        },
        None,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_stereo_and_rate_conversion() {
        let mut q = Queue::new(48000);
        for _ in 0..8000 {
            q.push(&[0.4f32, -0.6], 2);
        }
        assert_eq!(q.frames.len(), q.frames.capacity());
        let before = q.frames.len();
        let mut out = [0f32; 882];
        q.render(&mut out, 2, 44100);
        assert!(out.chunks_exact(2).all(|s| s == [0.4, -0.6]));
        assert!((479..=482).contains(&(before - q.frames.len())));
    }
}
