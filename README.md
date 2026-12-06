# Drumless IEM Studio

A Windows practice and monitoring app for drummers. Import one YouTube video or a local WAV, FLAC, or MP3. The studio separates the track, builds a click from detected beats, and speaks English section cues.

## Run the Windows release

Open **Drumless IEM Studio.exe** in the release folder. Keep the **worker** and **tools** folders beside it. The release includes Python, the AI models, FFmpeg, yt-dlp, and Deno. Imports, caches, and preferences go into **data** beside the executable. Copy the entire folder to keep them together.

Use Windows x64 with a CUDA capable NVIDIA GPU and driver. Local files work offline. Importing a new YouTube link needs an internet connection.

## Build and keep a rollback point

A source checkout needs Rust with MSVC build tools, uv, FFmpeg, ffprobe, yt-dlp, and Deno. Run `powershell -ExecutionPolicy Bypass -File .\setup-worker.ps1` once to create the Python 3.12 environment and download models. Use `-ModelsOnly` to refresh models in an existing environment. `cargo build --release --locked` builds the developer executable under `target\release`.

For a release, update the version in Cargo.toml, build with Cargo to refresh Cargo.lock, run `cargo test --locked`, and commit the source changes. Run `worker\.venv\Scripts\python.exe .\package-release.py` from the clean checkout. It produces a versioned folder under **releases** and writes the source commit and executable checksums to **release.json**. Tag the verified commit with `git tag -a v<version> -m "Windows release v<version>"`.

To use an earlier build, open its executable from its own release folder. To inspect or rebuild an earlier source version, run `git switch --detach v<version>` and switch back to your branch when finished. Keep old release folders to preserve the exact Python packages and model files used by each build.

## Practice

1. Choose **Session → Import song** to paste a YouTube link or choose an audio file. The **Settings** menu controls audio format, the separation model, and the count-in. Choose **Double-time** when the detector follows the half-time pulse of a song.
2. Press Space to play or pause. The arrow keys seek two seconds. Select a mixer strip to use **M** for mute or **S** for solo. Expand Music to mix Bass, Vocals and Other separately.
3. Seek to the start and end of a passage and use **Set A** and **Set B**, then turn on **Loop**.
4. Select a section flag and choose **Edit marker**, or drag the flag directly. **Add marker** creates a marker at the playhead. Saving or moving a spoken marker regenerates the cue track.
5. Select your headphones or audio interface from **Output** in the header. Choose **Stereo Practice** for listening. With **Live Split IEM**, the selected output's left channel carries mono backing for FOH. The right channel carries backing, click, cues, and original drums when unmuted.
6. Choose **Session → Save session…** before switching songs. The `.iem` file contains the rendered tracks, beat grid, markers, playhead, loop, and mixer settings. Use **Session → Open saved session…** to resume from the saved position without reprocessing the song.
7. Choose **Session → Export to Reaper…** and select a destination. Open the `.rpp` inside its new subfolder. Keep the seven WAVs next to it. The project starts with standalone component stems and reference drums muted.

## Models and file locations

- [Demucs](https://github.com/facebookresearch/demucs) separates the four stems on CUDA. [Beat This!](https://github.com/CPJKU/beat_this) compares the drum and bass grid with the full mix to cover quiet passages. [All-In-One](https://github.com/mir-aidj/all-in-one) predicts structure from the separated stems using the eight Harmonix checkpoints. Boundaries with uncertain chorus or repeated solo labels appear as Section change.
- [Piper](https://github.com/OHF-Voice/piper1-gpl) synthesizes English cues using [en_US-lessac-medium](https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/lessac/medium). Rust renders clicks, speaks the count on the click, and schedules section and drum cues one detected bar ahead. The app uses a four-beat count-in and uses detected downbeats through the song.
- Projects use the best audio stream YouTube makes available. WAV and FLAC preserve the decoded source at the chosen PCM settings.
- Model files live under `worker/models`. Developer builds use `%LOCALAPPDATA%\Drumless IEM Studio` for the cache and settings. Set `DRUMLESS_DATA` to override the data folder, or `DRUMLESS_WORKER` to use another local worker.
- Use **Activity** for detailed subprocess output. For a terminal run with the default settings, use `cargo run -- --process "<audio path or YouTube URL>" "<export directory>"`.


## Example export

The validation export used “Carefree” by Kevin MacLeod (incompetech.com), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Composer's track page](https://www.incompetech.com/music/royalty-free/index.html?isrc=USUAN1400037). [YouTube test input](https://www.youtube.com/watch?v=rZWLwz9_7o0).

Reaper 7.86 read all seven linked tracks, nine section regions and 326 tempo points. Each exported WAV starts at the same session position and contains 9,976,190 stereo frames at 48 kHz and 24 bits.
