use crate::{
    audio::PlaybackProgress,
    session::{self, Audio, Beat, Frame, Marker, Session, TRACKS},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

// The versioned header precedes JSON metadata and seven interleaved stereo f32 tracks.
const MAGIC: &[u8; 8] = b"DIEM\0\0\0\x01";
const MAX_METADATA: usize = 16 * 1024 * 1024;
const FRAME_BYTES: usize = size_of::<Frame>();
const BLOCK_FRAMES: usize = 4096;

#[derive(Serialize, Deserialize)]
struct Metadata {
    title: String,
    rate: u32,
    bits: u16,
    lead: f64,
    frames: usize,
    beats: Vec<Beat>,
    markers: Vec<Marker>,
    progress: PlaybackProgress,
}

pub fn save(path: &Path, session: &Session, progress: PlaybackProgress) -> Result<()> {
    let metadata = serde_json::to_vec(&Metadata {
        title: session.title.clone(),
        rate: session.rate,
        bits: session.bits,
        lead: session.lead,
        frames: session.frames,
        beats: session.beats.clone(),
        markers: session.markers.clone(),
        progress,
    })?;
    ensure!(
        metadata.len() <= MAX_METADATA,
        "Session metadata is too large"
    );
    ensure!(
        session
            .tracks
            .iter()
            .all(|track| track.len() == session.frames),
        "Session tracks have different lengths"
    );
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut writer = BufWriter::new(staged.as_file_mut());
        writer.write_all(MAGIC)?;
        writer.write_all(&(metadata.len() as u32).to_le_bytes())?;
        writer.write_all(&metadata)?;
        let mut bytes = [0; BLOCK_FRAMES * FRAME_BYTES];
        for track in &session.tracks {
            for frames in track.chunks(BLOCK_FRAMES) {
                for (frame, buffer) in frames.iter().zip(bytes.as_chunks_mut::<FRAME_BYTES>().0) {
                    buffer[..4].copy_from_slice(&frame[0].to_le_bytes());
                    buffer[4..].copy_from_slice(&frame[1].to_le_bytes());
                }
                writer.write_all(&bytes[..frames.len() * FRAME_BYTES])?;
            }
        }
        writer.flush()?;
    }
    staged.as_file().sync_all()?;
    staged
        .persist(path)
        .with_context(|| format!("Save {}", path.display()))?;
    Ok(())
}

pub fn load(path: &Path) -> Result<(Session, PlaybackProgress)> {
    let file = File::open(path).with_context(|| format!("Open {}", path.display()))?;
    let file_size = file.metadata()?.len();
    let mut reader = BufReader::new(file);
    let mut header = [0; 12];
    reader
        .read_exact(&mut header)
        .context("Read session header")?;
    ensure!(&header[..8] == MAGIC, "Unsupported session file");
    let metadata_size = u32::from_le_bytes(header[8..].try_into()?) as usize;
    ensure!(
        metadata_size <= MAX_METADATA && (metadata_size + header.len()) as u64 <= file_size,
        "Invalid session metadata size"
    );
    let mut bytes = vec![0; metadata_size];
    reader.read_exact(&mut bytes)?;
    let metadata: Metadata = serde_json::from_slice(&bytes).context("Read session metadata")?;
    ensure!(
        (metadata.frames as u64).checked_mul((TRACKS * FRAME_BYTES) as u64)
            == Some(file_size - (metadata_size + header.len()) as u64),
        "Session audio is incomplete or has an incorrect length"
    );
    let duration = metadata.frames as f64 / f64::from(metadata.rate);
    ensure!(
        metadata.frames > 0
            && [44_100, 48_000].contains(&metadata.rate)
            && [16, 24].contains(&metadata.bits)
            && (0.0..=duration).contains(&metadata.lead)
            && metadata.beats.len() >= 2
            && metadata
                .beats
                .windows(2)
                .all(|pair| pair[0].time < pair[1].time)
            && metadata
                .beats
                .iter()
                .all(|beat| (0.0..=duration).contains(&beat.time))
            && metadata
                .markers
                .iter()
                .all(|marker| (0.0..=duration).contains(&marker.time))
            && metadata
                .progress
                .gain
                .iter()
                .all(|gain| (0.0..=2.0).contains(gain)),
        "Invalid session timing or mixer settings"
    );

    let mut tracks = Vec::<Audio>::with_capacity(TRACKS);
    let mut bytes = [0; BLOCK_FRAMES * FRAME_BYTES];
    for _ in 0..TRACKS {
        let mut track = Vec::new();
        track.try_reserve_exact(metadata.frames)?;
        while track.len() < metadata.frames {
            let frames = BLOCK_FRAMES.min(metadata.frames - track.len());
            let block = &mut bytes[..frames * FRAME_BYTES];
            reader.read_exact(block)?;
            for frame in block.as_chunks::<FRAME_BYTES>().0 {
                track.push([
                    f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]),
                    f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]),
                ]);
            }
        }
        tracks.push(track.into());
    }
    let tracks: [Audio; TRACKS] = tracks.try_into().expect("one buffer per track");
    let waves = tracks.each_ref().map(|track| session::wave(track));
    Ok((
        Session {
            title: metadata.title,
            rate: metadata.rate,
            bits: metadata.bits,
            lead: metadata.lead,
            frames: metadata.frames,
            beats: metadata.beats,
            markers: metadata.markers,
            tracks,
            waves,
        },
        metadata.progress,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Transport;
    use std::sync::{Arc, atomic::Ordering::Relaxed};

    #[test]
    fn saved_session_restores_rendered_audio_and_practice_progress() {
        let frames = BLOCK_FRAMES + 37;
        let tracks = std::array::from_fn(|index| {
            let mut track = vec![[0.0, 0.0]; frames];
            track[0] = [index as f32 * 0.1, -0.02];
            track[frames - 1] = [-0.15, index as f32 * -0.1];
            Audio::from(track)
        });
        let session = Session {
            title: "Practice".into(),
            rate: 48_000,
            bits: 24,
            lead: 0.0,
            frames,
            beats: vec![
                Beat {
                    time: 0.0,
                    bar: 1,
                    count: 1,
                },
                Beat {
                    time: 0.05,
                    bar: 1,
                    count: 2,
                },
            ],
            markers: vec![Marker {
                time: 0.05,
                label: "Break".into(),
                cue: true,
                drum_event: true,
            }],
            waves: tracks.each_ref().map(|track| session::wave(track)),
            tracks,
        };
        let mut progress = Transport::new().progress();
        progress.cursor = 100;
        progress.loop_a = 25;
        progress.loop_b = 2000;
        progress.looping = true;
        progress.split = true;
        progress.expanded = true;
        progress.gain[2] = 0.35;
        progress.mute_mask = 3;
        progress.solo_mask = 4;

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Practice.iem");
        save(&path, &session, progress).unwrap();
        progress.cursor = 600;
        save(&path, &session, progress).unwrap();

        let (opened, recalled) = load(&path).unwrap();
        assert_eq!(opened.tracks, session.tracks);
        assert_eq!(opened.waves, session.waves);
        assert_eq!(opened.beats[1].time, session.beats[1].time);
        assert_eq!(opened.markers[0].label, "Break");
        assert!(opened.markers[0].cue && opened.markers[0].drum_event);
        let transport = Transport::new();
        transport.install(Arc::new(opened));
        transport.restore_progress(recalled, frames as u64);
        assert_eq!(transport.progress(), progress);
        assert!(!transport.playing.load(Relaxed));

        let file = File::options().write(true).open(&path).unwrap();
        file.set_len(file.metadata().unwrap().len() - 1).unwrap();
        assert!(load(&path).is_err());
    }
}
