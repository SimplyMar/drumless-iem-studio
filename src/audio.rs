use crate::session::{Frame, Session, TRACKS};
use crate::sound_check::{Preview, Test};
use anyhow::{Context, Result, bail};
use arc_swap::ArcSwapOption;
use cpal::{
    FromSample, SizedSample,
    traits::{DeviceTrait, HostTrait},
};
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
};

const NO_SEEK: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct PlaybackProgress {
    pub cursor: u64,
    pub loop_a: u64,
    pub loop_b: u64,
    pub looping: bool,
    pub split: bool,
    pub expanded: bool,
    pub mute_mask: u32,
    pub solo_mask: u32,
    pub gain: [f32; TRACKS],
}

pub struct Transport {
    pub session: ArcSwapOption<Session>,
    pub sound_check: ArcSwapOption<Preview>,
    pub playing: AtomicBool,
    pub split: AtomicBool,
    pub expanded: AtomicBool,
    pub looping: AtomicBool,
    pub loop_a: AtomicU64,
    pub loop_b: AtomicU64,
    pub cursor: AtomicU64,
    pub seek: AtomicU64,
    pub mute_mask: AtomicU32,
    pub solo_mask: AtomicU32,
    pub gain: [AtomicU32; TRACKS],
    pub peaks: [AtomicU32; TRACKS],
    pub output_peaks: [AtomicU32; 2],
}

impl Transport {
    pub fn new() -> Self {
        Self {
            session: ArcSwapOption::empty(),
            sound_check: ArcSwapOption::empty(),
            playing: false.into(),
            split: false.into(),
            expanded: false.into(),
            looping: false.into(),
            loop_a: 0.into(),
            loop_b: 0.into(),
            cursor: 0.into(),
            seek: NO_SEEK.into(),
            mute_mask: 2.into(),
            solo_mask: 0.into(),
            gain: [1.0_f32, 0.8, 0.4, 0.7, 1.0, 1.0, 1.0].map(|v| v.to_bits().into()),
            peaks: std::array::from_fn(|_| 0.into()),
            output_peaks: std::array::from_fn(|_| 0.into()),
        }
    }

    pub fn install(&self, session: Arc<Session>) {
        self.stop_sound_check();
        self.playing.store(false, Relaxed);
        self.looping.store(false, Relaxed);
        self.loop_a.store(0, Relaxed);
        self.loop_b.store(session.frames as u64, Relaxed);
        self.seek_to(0);
        self.session.store(Some(session));
    }

    pub fn seek_to(&self, frame: u64) {
        self.cursor.store(frame, Relaxed);
        self.seek.store(frame, Relaxed);
    }

    pub fn stop(&self) {
        self.stop_sound_check();
        self.playing.store(false, Relaxed);
        self.seek_to(0);
    }

    pub fn start_sound_check(&self, test: Test, channels: u16) {
        let split = self.split.load(Relaxed) && channels >= 2;
        if test.supported(channels, split) {
            let preview = Arc::new(Preview::new(test, split));
            self.playing.store(false, Relaxed);
            self.sound_check.store(Some(preview));
        }
    }

    pub fn stop_sound_check(&self) {
        self.sound_check.store(None);
    }

    pub fn set_split(&self, split: bool) {
        if self.split.load(Relaxed) != split {
            self.stop_sound_check();
            self.split.store(split, Relaxed);
        }
    }

    pub fn progress(&self) -> PlaybackProgress {
        PlaybackProgress {
            cursor: self.cursor.load(Relaxed),
            loop_a: self.loop_a.load(Relaxed),
            loop_b: self.loop_b.load(Relaxed),
            looping: self.looping.load(Relaxed),
            split: self.split.load(Relaxed),
            expanded: self.expanded.load(Relaxed),
            mute_mask: self.mute_mask.load(Relaxed),
            solo_mask: self.solo_mask.load(Relaxed),
            gain: self
                .gain
                .each_ref()
                .map(|gain| f32::from_bits(gain.load(Relaxed))),
        }
    }

    pub fn restore_progress(&self, progress: PlaybackProgress, frames: u64) {
        let a = progress.loop_a.min(frames);
        let b = progress.loop_b.min(frames);
        self.loop_a.store(a, Relaxed);
        self.loop_b.store(b, Relaxed);
        self.looping.store(progress.looping && a < b, Relaxed);
        self.set_split(progress.split);
        self.expanded.store(progress.expanded, Relaxed);
        self.mute_mask.store(progress.mute_mask, Relaxed);
        self.solo_mask.store(progress.solo_mask, Relaxed);
        for (gain, stored) in self.gain.iter().zip(progress.gain) {
            gain.store(stored.to_bits(), Relaxed);
        }
        self.seek_to(progress.cursor.min(frames));
    }
}

#[derive(Clone)]
pub struct OutputDevice {
    pub name: String,
    device: cpal::Device,
}

impl OutputDevice {
    fn new(device: cpal::Device) -> Self {
        let name = device.name().unwrap_or_else(|_| "Unnamed output".into());
        Self { name, device }
    }

    pub fn open(
        &self,
        transport: Arc<Transport>,
        errors: impl FnMut(cpal::StreamError) + Send + 'static,
    ) -> Result<(cpal::Stream, u16)> {
        let settings = self.device.default_output_config()?;
        let config = settings.config();
        let stream = match settings.sample_format() {
            cpal::SampleFormat::F32 => stream::<f32>(&self.device, &config, transport, errors)?,
            cpal::SampleFormat::F64 => stream::<f64>(&self.device, &config, transport, errors)?,
            cpal::SampleFormat::I16 => stream::<i16>(&self.device, &config, transport, errors)?,
            cpal::SampleFormat::I32 => stream::<i32>(&self.device, &config, transport, errors)?,
            cpal::SampleFormat::U16 => stream::<u16>(&self.device, &config, transport, errors)?,
            other => bail!("Unsupported output sample format {other}"),
        };
        Ok((stream, config.channels))
    }
}

pub fn output_devices() -> Result<Vec<OutputDevice>> {
    let mut devices: Vec<_> = cpal::default_host()
        .output_devices()?
        .map(OutputDevice::new)
        .collect();
    devices.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(devices)
}

pub fn requested_output(name: Option<&str>) -> Result<OutputDevice> {
    if let Some(name) = name {
        let mut matches = output_devices()?.into_iter().filter(|d| d.name == name);
        let device = matches
            .next()
            .with_context(|| format!("{name} is unavailable. Choose an output."))?;
        if matches.next().is_some() {
            bail!("Multiple outputs are named {name}. Choose an output.");
        }
        Ok(device)
    } else {
        cpal::default_host()
            .default_output_device()
            .map(OutputDevice::new)
            .context("No Windows default output. Choose an output.")
    }
}

fn stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    transport: Arc<Transport>,
    errors: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<cpal::Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let output_rate = f64::from(config.sample_rate.0);
    let mut position = 0.0_f64;
    Ok(device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            let session = transport.session.load();
            let request = transport.seek.swap(NO_SEEK, Relaxed);
            if request != NO_SEEK {
                position = request as f64;
            }
            let mut peaks = [0.0_f32; TRACKS];
            let mut outputs = [0.0_f32; 2];
            let check = transport.sound_check.load();
            if let Some(preview) = check.as_ref().filter(|preview| preview.active()) {
                outputs = preview.render(data, channels, output_rate);
            } else if let Some(session) =
                session.as_ref().filter(|_| transport.playing.load(Relaxed))
            {
                let mix = Mix::snapshot(&transport);
                let step = f64::from(session.rate) / output_rate;
                let a = transport.loop_a.load(Relaxed) as f64;
                let b = transport.loop_b.load(Relaxed).min(session.frames as u64) as f64;
                let looping = transport.looping.load(Relaxed) && a < b;
                for output in data.chunks_exact_mut(channels) {
                    if looping && position >= b {
                        position = a + (position - b) % (b - a);
                    }
                    let signal = if position < session.frames as f64 {
                        let frame = mix.frame(session, position, &mut peaks);
                        position += step;
                        frame
                    } else {
                        transport.playing.store(false, Relaxed);
                        [0.0; 2]
                    };
                    for (peak, value) in outputs.iter_mut().zip(signal) {
                        *peak = peak.max(value.abs());
                    }
                    write_frame(output, signal, mix.split);
                }
                if transport.seek.load(Relaxed) == NO_SEEK {
                    transport
                        .cursor
                        .store((position as u64).min(session.frames as u64), Relaxed);
                }
            } else {
                data.fill(T::EQUILIBRIUM);
            }
            for (target, value) in transport
                .peaks
                .iter()
                .zip(peaks)
                .chain(transport.output_peaks.iter().zip(outputs))
            {
                let previous = f32::from_bits(target.load(Relaxed));
                target.store(value.max(previous * 0.91).to_bits(), Relaxed);
            }
        },
        errors,
        None,
    )?)
}

pub(crate) fn write_frame<T: SizedSample + FromSample<f32>>(
    output: &mut [T],
    [left, right]: Frame,
    split: bool,
) -> Frame {
    let (left, right) = if output.len() == 1 {
        // Preserve the music-only feed if the default device is mono in Live Split.
        (if split { left } else { (left + right) * 0.5 }, 0.0)
    } else {
        (left, right)
    };
    let left = left.clamp(-1.0, 1.0);
    let right = right.clamp(-1.0, 1.0);
    output[0] = T::from_sample(left);
    if output.len() >= 2 {
        output[1] = T::from_sample(right);
        output[2..].fill(T::EQUILIBRIUM);
    }
    [left, right]
}

pub(crate) fn route_mix(music: Frame, monitor: Frame, split: bool) -> Frame {
    if split {
        let backing = (music[0] + music[1]) * 0.5;
        [backing, backing + (monitor[0] + monitor[1]) * 0.5]
    } else {
        [music[0] + monitor[0], music[1] + monitor[1]]
    }
}

struct Mix {
    gain: [f32; TRACKS],
    split: bool,
}

impl Mix {
    fn snapshot(state: &Transport) -> Self {
        let expanded = state.expanded.load(Relaxed);
        let mute = state.mute_mask.load(Relaxed);
        let solo = state.solo_mask.load(Relaxed) & if expanded { 0x7e } else { 0x0f };
        let music_solo = expanded && state.solo_mask.load(Relaxed) & 1 != 0;
        let gain = |index: usize| f32::from_bits(state.gain[index].load(Relaxed));
        Self {
            split: state.split.load(Relaxed),
            gain: std::array::from_fn(|i| {
                let music_child = i >= 4;
                let visible = if expanded { i != 0 } else { !music_child };
                let audible = mute & (1 << i) == 0 && (!music_child || mute & 1 == 0);
                let selected = if music_solo {
                    (music_child && (solo & 0x70 == 0 || solo & (1 << i) != 0))
                        || (!music_child && solo & (1 << i) != 0)
                } else {
                    solo == 0 || solo & (1 << i) != 0
                };
                if visible && audible && selected {
                    gain(i) * if music_child { gain(0) } else { 1.0 }
                } else {
                    0.0
                }
            }),
        }
    }

    fn frame(&self, session: &Session, position: f64, peaks: &mut [f32; TRACKS]) -> Frame {
        let index = position as usize;
        let fraction = (position - index as f64) as f32;
        let mut music = [0.0; 2];
        let mut monitor = [0.0; 2];
        for (i, (peak, &gain)) in peaks.iter_mut().zip(&self.gain).enumerate() {
            if gain == 0.0 {
                continue;
            }
            let samples = &session.tracks[i];
            let x = samples[index];
            let y = samples.get(index + 1).copied().unwrap_or(x);
            let frame =
                std::array::from_fn::<_, 2, _>(|c| (x[c] + (y[c] - x[c]) * fraction) * gain);
            *peak = peak.max(frame[0].abs()).max(frame[1].abs());
            let bus = if i == 0 || i >= 4 {
                &mut music
            } else {
                &mut monitor
            };
            for c in 0..2 {
                bus[c] += frame[c];
            }
        }
        peaks[0] = peaks[0].max(music[0].abs()).max(music[1].abs());
        route_mix(music, monitor, self.split)
    }
}

pub fn db(value: f32) -> f32 {
    if value <= 0.0 {
        -80.0
    } else {
        (20.0 * value.log10()).max(-80.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Beat;

    fn session() -> Session {
        let tracks = [
            [0.20, 0.40],
            [0.10, 0.10],
            [0.50, 0.50],
            [0.14, 0.14],
            [0.06, 0.14],
            [0.05, 0.05],
            [0.09, 0.21],
        ]
        .map(|frame| Arc::from([frame; 2]));
        Session {
            edited_grid: false,
            grid_correction: None,
            title: "Routing fixture".into(),
            rate: 48_000,
            bits: 24,
            lead: 0.0,
            frames: 2,
            beats: vec![Beat {
                time: 0.0,
                bar: 1,
                count: 1,
            }],
            markers: vec![],
            tracks,
            waves: std::array::from_fn(|_| vec![]),
        }
    }

    #[test]
    fn live_split_keeps_monitor_signals_out_of_foh() {
        let s = session();
        let state = Transport::new();
        let mut peaks = [0.0; TRACKS];
        state.split.store(true, Relaxed);
        state.mute_mask.store(0, Relaxed);
        let [left, right] = Mix::snapshot(&state).frame(&s, 0.5, &mut peaks);
        assert!((left - 0.30).abs() < 1e-6);
        assert!((right - (0.30 + 0.10 * 0.8 + 0.50 * 0.4 + 0.14 * 0.7)).abs() < 1e-6);

        state.solo_mask.store(1 << 2, Relaxed);
        let [left, right] = Mix::snapshot(&state).frame(&s, 0.5, &mut peaks);
        assert_eq!(left, 0.0);
        assert!((right - 0.20).abs() < 1e-6);
    }

    #[test]
    fn expanding_music_replaces_the_backing_bus_and_respects_group_mute() {
        let s = session();
        let state = Transport::new();
        let mut peaks = [0.0; TRACKS];
        state.mute_mask.store(0x0e, Relaxed);
        let collapsed = Mix::snapshot(&state).frame(&s, 0.0, &mut peaks);
        state.expanded.store(true, Relaxed);
        let expanded = Mix::snapshot(&state).frame(&s, 0.0, &mut peaks);
        for channel in 0..2 {
            assert!((collapsed[channel] - expanded[channel]).abs() < 1e-6);
        }
        state.mute_mask.fetch_or(1, Relaxed);
        assert_eq!(Mix::snapshot(&state).frame(&s, 0.0, &mut peaks), [0.0; 2]);
    }

    #[test]
    fn sound_check_pauses_at_the_playhead_and_respects_device_and_routing_changes() {
        let state = Transport::new();
        state.install(Arc::new(session()));
        state.seek_to(1);
        state.playing.store(true, Relaxed);
        let progress = state.progress();

        state.start_sound_check(Test::Foh, 2);
        assert!(state.sound_check.load().is_none());
        assert!(state.playing.load(Relaxed));
        state.start_sound_check(Test::Cue, 2);
        assert!(state.sound_check.load().as_ref().unwrap().active());
        assert!(!state.playing.load(Relaxed));
        assert_eq!(state.progress(), progress);

        state.set_split(true);
        assert!(state.sound_check.load().is_none());
        state.start_sound_check(Test::Iem, 1);
        assert!(state.sound_check.load().is_none());
        state.start_sound_check(Test::Iem, 2);
        assert_eq!(state.sound_check.load().as_ref().unwrap().test, Test::Iem);
        state.stop_sound_check();
        assert_eq!(state.progress().cursor, progress.cursor);
        assert!(!state.playing.load(Relaxed));
    }
}
