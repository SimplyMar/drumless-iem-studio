use crate::{
    audio::{route_mix, write_frame},
    session::{Audio, Beat, Frame, make_click},
};
use cpal::{FromSample, SizedSample};
use std::{
    f32::consts::TAU,
    io::Cursor,
    sync::{
        OnceLock,
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
    },
};

const RATE: u32 = 22_050;
const MAX_PEAK: f32 = 0.031_622_775; // −30 dBFS

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    Backing,
    Click,
    Cue,
    Foh,
    Iem,
}

impl Test {
    pub fn label(self) -> &'static str {
        match self {
            Self::Backing => "Backing",
            Self::Click => "Click",
            Self::Cue => "Voice cue",
            Self::Foh => "FOH left",
            Self::Iem => "IEM right",
        }
    }

    pub fn supported(self, channels: u16, split: bool) -> bool {
        channels > 0 && (!matches!(self, Self::Foh | Self::Iem) || channels >= 2 && split)
    }
}

pub struct Preview {
    pub test: Test,
    clip: Audio,
    split: bool,
    position: AtomicU64,
    peaks: [AtomicU32; 2],
}

impl Preview {
    pub fn new(test: Test, split: bool) -> Self {
        static BACKING: OnceLock<Audio> = OnceLock::new();
        static CLICK: OnceLock<Audio> = OnceLock::new();
        static CUE: OnceLock<Audio> = OnceLock::new();
        let clip = match test {
            Test::Backing | Test::Foh | Test::Iem => BACKING.get_or_init(backing),
            Test::Click => CLICK.get_or_init(click),
            Test::Cue => CUE.get_or_init(cue),
        };
        Self {
            test,
            clip: clip.clone(),
            split,
            position: 0.into(),
            peaks: [0.into(), 0.into()],
        }
    }

    pub fn active(&self) -> bool {
        f64::from_bits(self.position.load(Relaxed)) < self.clip.len() as f64
    }

    pub fn peaks(&self) -> Frame {
        self.peaks
            .each_ref()
            .map(|peak| f32::from_bits(peak.load(Relaxed)))
    }

    pub fn render<T: SizedSample + FromSample<f32>>(
        &self,
        data: &mut [T],
        channels: usize,
        output_rate: f64,
    ) -> Frame {
        let mut position = f64::from_bits(self.position.load(Relaxed));
        let step = f64::from(RATE) / output_rate;
        let mut block_peaks = [0.0_f32; 2];
        for output in data.chunks_exact_mut(channels) {
            let signal = self.frame(position);
            position += step;
            let routed = write_frame(output, signal, false);
            for (peak, value) in block_peaks.iter_mut().zip(routed) {
                *peak = peak.max(value.abs());
            }
        }
        for (peak, value) in self.peaks.iter().zip(block_peaks) {
            let previous = f32::from_bits(peak.load(Relaxed));
            peak.store(value.max(previous).to_bits(), Relaxed);
        }
        self.position.store(position.to_bits(), Relaxed);
        block_peaks
    }

    fn frame(&self, position: f64) -> Frame {
        let index = position as usize;
        let Some([sample, _]) = self.clip.get(index).copied() else {
            return [0.0; 2];
        };
        let next = self.clip.get(index + 1).map_or(0.0, |frame| frame[0]);
        let fraction = (position - index as f64) as f32;
        let signal = (sample + (next - sample) * fraction).clamp(-1.0, 1.0) * MAX_PEAK;
        match self.test {
            Test::Backing => route_mix([signal; 2], [0.0; 2], self.split),
            Test::Click | Test::Cue => route_mix([0.0; 2], [signal; 2], self.split),
            Test::Foh => [signal, 0.0],
            Test::Iem => [0.0, signal],
        }
    }
}

fn backing() -> Audio {
    let notes = [
        [130.81, 164.81, 196.00],
        [110.00, 130.81, 164.81],
        [87.31, 110.00, 130.81],
        [98.00, 123.47, 146.83],
    ];
    let samples_per_chord = RATE as usize / 2;
    (0..notes.len() * samples_per_chord)
        .map(|index| {
            let time = (index % samples_per_chord) as f32 / RATE as f32;
            let envelope = (time / 0.018).min(1.0) * ((0.5 - time) / 0.08).clamp(0.0, 1.0);
            let [root, third, fifth] = notes[index / samples_per_chord];
            let tone = |frequency: f32| (TAU * time * frequency).sin();
            let sample = envelope
                * (0.34 * tone(root / 2.0)
                    + 0.28 * tone(root)
                    + 0.19 * tone(third)
                    + 0.19 * tone(fifth));
            [sample; 2]
        })
        .collect()
}

fn click() -> Audio {
    let beats = [1, 2, 3, 4].map(|count| Beat {
        time: f64::from(count - 1) * 0.5,
        bar: 1,
        count,
    });
    make_click(&beats, RATE as usize * 2, RATE)
}

fn cue() -> Audio {
    let mut reader =
        hound::WavReader::new(Cursor::new(include_bytes!("../assets/sound-check-cue.wav")))
            .expect("embedded sound check WAV");
    reader
        .samples::<i16>()
        .map(|sample| [f32::from(sample.expect("embedded PCM sample")) / 32768.0; 2])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_are_quiet_and_only_reach_the_intended_channels() {
        for (test, split, audible) in [
            (Test::Backing, false, [true, true]),
            (Test::Click, false, [true, true]),
            (Test::Cue, false, [true, true]),
            (Test::Backing, true, [true, true]),
            (Test::Click, true, [false, true]),
            (Test::Cue, true, [false, true]),
            (Test::Foh, true, [true, false]),
            (Test::Iem, true, [false, true]),
        ] {
            let preview = Preview::new(test, split);
            let mut output = vec![1.0_f32; 48_000 * 3 * 4];
            preview.render(&mut output, 4, 48_000.0);
            for frame in output.as_chunks::<4>().0 {
                assert!(frame.iter().all(|sample| sample.abs() <= MAX_PEAK));
                assert_eq!(frame[2..], [0.0; 2]);
            }
            assert_eq!(preview.peaks().map(|peak| peak > 0.0), audible);
            assert_eq!(output[output.len() - 4..], [0.0; 4]);
            assert!(!preview.active(), "{test:?} should be finished");
        }

        let preview = Preview::new(Test::Cue, false);
        let mut mono = vec![0.0_f32; 44_100 * 3];
        let [mono_peak, right] = preview.render(&mut mono, 1, 44_100.0);
        assert!(mono_peak > 0.0);
        assert_eq!(right, 0.0);
    }
}
