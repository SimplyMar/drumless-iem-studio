# Drumless IEM Studio

**A Windows practice desk for drummers.** Turn a song into a drumless backing track, a tempo-mapped click, and spoken cues. Keep them together in your headphones or export them to REAPER.

[**Download Windows Setup**](https://github.com/SimplyMar/drumless-iem-studio/releases/download/v0.4.1/Drumless-IEM-Studio-Setup-0.4.1-win-x64.exe) · [Releases](https://github.com/SimplyMar/drumless-iem-studio/releases) · [Video demo](https://github.com/SimplyMar/drumless-iem-studio/releases/download/v0.2.2/Drumless-IEM-Studio-Demo.mp4) · [Listen to the IEM mix](docs/demo/media/carefree-iem.mp3) · [Panduan Bahasa Indonesia](docs/panduan-id.md)

![The Carefree practice session, with backing, original drums, click, voice cues, and monitor mixer](docs/demo/media/studio.webp)

## Install on Windows

1. Download and run **Drumless-IEM-Studio-Setup-0.4.1-win-x64.exe**. The installer is unsigned, so Windows may display a publisher prompt. The release includes a SHA-256 checksum.
2. Choose **Full setup with local AI** to import and process new songs. Setup downloads Python, CUDA libraries, models, and media tools automatically. This option needs Windows 10/11 x64, internet for setup, and an NVIDIA GPU with a CUDA-capable driver. Allow around **15 GB of free space** for downloads, the runtime, and practice sessions.
3. Launch **Drumless IEM Studio** from Start. You can process local audio offline after setup. Importing from YouTube requires internet.
4. Choose **Playback of saved sessions** to rehearse existing `.iem` files on a Windows PC without the AI runtime or CUDA.

If a download times out, open **Set up or repair local AI** from Start. Find the setup log in `%LOCALAPPDATA%\Drumless IEM Studio\runtime-setup.log`.

## Your first rehearsal

| Task | In the app |
| --- | --- |
| Load a song | **Session → Import song**. Pick a WAV, FLAC, or MP3, or paste a YouTube link you are authorized to use. Follow progress in **Activity**. |
| Send audio to your IEM | Plug in your headphones or interface, open **Output**, and select the matching Windows device. In **Stereo Practice**, you hear the monitor mix in both ears. |
| Confirm your output | In **Output → Sound Check IEM**, play **Backing**, **Click**, or **Voice cue** at a fixed ceiling of −30 dBFS. Enable **Live Split IEM** for separate **FOH left** and **IEM right** tests. |
| Change the mix | Backing, original drums, click, and voice have independent faders, mute, and solo. Expand the Music lane to mix bass, vocals, and other instruments individually. |
| Repeat a passage | Put the playhead at each end and use **Set A**, **Set B**, then **Loop**. Space plays or pauses, and the arrow keys seek by two seconds. |
| Edit a cue | Select a section flag and choose **Edit marker**, drag a flag to move it, or choose **Add marker** at the playhead. The voice track updates after the edit. |
| Correct the beat grid | Use **Edit beat grid** above the timeline. For half-tempo detection on new imports, use **Settings → Double-time**. |
| Save your place | Save the song once with **Session → Save session…**, then use **Recent Sessions → Resume** from the start screen. |
| Rehearse a set | Open **Setlist**, add saved sessions, and order them with **Up** and **Down**. Click a song or use **Next song**. |
| Export to REAPER | Choose **Session → Export to Reaper…**. Open the generated `.rpp` and keep the seven WAVs beside it. |

<details>
<summary>Output and Live Split IEM screenshots</summary>

![Output dropdown showing available Windows audio devices](docs/demo/media/output.webp)

![Live Split IEM selected with left and right assignments above the mixer](docs/demo/media/live-split.webp)

With **Live Split IEM**, the selected device uses the **left** channel for mono backing to FOH and the **right** channel for backing, click, cues, and reference drums when unmuted. Route those two channels separately on your audio interface or mixer. Choose **Stereo Practice** for ordinary headphone listening.

Sound Check uses short built-in clips and works with an empty session. It pauses any current song at its playhead. Each test ends automatically, and **Stop test** or **Esc** cancels it. The L/R readout shows the peak reached by that test. The test spoken sample was synthesized with [Piper LJ Speech](https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/ljspeech/medium/MODEL_CARD).

![Sound Check IEM with the IEM right test active and a signal on the right channel only](docs/sound-check.webp)

</details>

<details>
<summary>Save and reopen a session</summary>

![The Session menu with import, open, save, and REAPER export](docs/demo/media/session.webp)

A `.iem` session includes rendered audio, beat and section markers, voice cues, the playhead, loop, and mixer settings. It reopens without the original audio or another AI pass. Long sessions can take several hundred MB. The output device is a separate app preference.

After the first save, the app autosaves practice progress on this computer every four seconds and when you switch sessions or close the app. The app stores that progress in its session library without rewriting the `.iem` audio. Use **Save session** to embed the latest settings or rendered track changes in the portable file. **Next song** loads the next entry paused, at its saved position.

</details>

## Correct the beat grid

1. Zoom in and move the playhead to a downbeat. Choose **First beat here** to start bar 1 in 4/4, or use **Shift** to move the whole grid by a number of milliseconds.
2. For local drift, move near the beat that needs correction and choose **Select nearest beat**. Move the playhead to where the beat should land and choose **Set anchor here**. Place anchors at two or more beats to adjust the timing between them.
3. Choose **Render click & cues**. The original stems are reused, and Piper supplies any speech missing from the local cache. **Save session** keeps the applied anchors, corrected grid, and newly rendered tracks. After reopening the session, select any saved anchor in **Edit beat grid → Anchors** to adjust it.

## Hear and see the output

- [**Carefree IEM mix**](docs/demo/media/carefree-iem.mp3) · A 17-second mix of three actual export tracks. Listen for the spoken count-in followed by the backing track and click.
- [**Carefree starter session**](https://github.com/SimplyMar/drumless-iem-studio/releases/download/v0.2.2/Carefree-Practice.iem) · Open it directly with **Open saved session…** to try the mixer and timeline.
- [**Validation results**](docs/validation.md) · REAPER exports, the “Go” break and re-entry timing, and saved-session playback.
- [**What's new**](CHANGELOG.md) · Changes by version. Earlier Git tags are available for rollback.

“Carefree” by Kevin MacLeod ([original track](https://www.incompetech.com/music/royalty-free/index.html?isrc=USUAN1400037)) is used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The demo shortens the original and adds stem separation, a synthesized count-in and click, gain adjustments, and a fade.

## Build from source

Install the Windows x64 Rust MSVC toolchain, Visual C++ Build Tools, uv, FFmpeg with ffprobe, yt-dlp, and Deno. Then run:

~~~powershell
powershell -ExecutionPolicy Bypass -File .\setup-worker.ps1
cargo test --locked
cargo build --release --locked
~~~

Find the executable in `target\release`. The [installer build guide](installer/README.md) covers Setup.exe builds. Checkout a named Git tag to rebuild an earlier version.

The local worker uses [Demucs](https://github.com/facebookresearch/demucs) for stems, [Beat This!](https://github.com/CPJKU/beat_this) for the beat grid, [All-In-One](https://github.com/mir-aidj/all-in-one) for section suggestions, and [Piper](https://github.com/OHF-Voice/piper1-gpl) with [Lessac](https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/lessac/medium) for English cues. The studio schedules section and drum cues one detected bar ahead. Check the first rehearsal against the track and adjust markers if needed.

If you find a timing or output issue, [open an issue](https://github.com/SimplyMar/drumless-iem-studio/issues/new) with the version, audio device, and timestamp or app log. If this helps your practice, a GitHub star helps other drummers find it.
