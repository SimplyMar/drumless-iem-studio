# Validation

## Carefree · playback and REAPER

The starter session was made from an excerpt of “Carefree” by Kevin MacLeod. It opens in Stereo Practice with the original drum track muted and the backing, click, and voice tracks enabled. The [17-second audio mix](demo/media/carefree-iem.mp3) uses the exported backing, click, and voice WAVs. The [screen captures](../README.md#your-first-rehearsal) were taken in the Windows app using the excerpt.

A prior run of the full song exported seven aligned stereo WAVs at 48 kHz and 24-bit. All seven files had 9,976,190 frames. REAPER 7.86 opened the generated project with nine section regions and 326 tempo points. The labels in that early export were a baseline from before the section detector correction.

## Go · click and drum cues

The validation script measured click onsets and correlated the spoken-cue WAV with the synthesized voice clips. Times below start at the beginning of the source audio. The app's transport adds a two-second count-in for this session.

| Event | Cue in source time | Transition | Lead |
| --- | --- | --- | --- |
| Break | 2:50.000 | 2:52.000 | One 4/4 bar at 120 BPM |
| Drums in | 3:22.000 | 3:24.000 | One 4/4 bar at 120 BPM |

All 69 measured clicks from 2:50 through 3:24 matched the export's 120 BPM grid, with 0.5 seconds between clicks and the expected accents on 18 downbeats. This measures click render timing against the grid for this recording. Other songs may have tempo changes, ambiguous downbeats, or sections that need manual edits.

The Windows app saved “Go” at 1:39.534 with an active loop and click muted. After importing “Carefree,” reopening the saved “Go” session restored the playhead, loop, and mixer without analysis. The sample mix and downloadable session use only the CC-licensed “Carefree” recording.

## v0.4.0 · beat grid and saved practice

- A +120 ms grid shift on a test copy of “Go” produced click starts at the expected samples on all 64 beats through the break. The corrected grid scheduled “Break” and “Drums in” at 2:50.120 and 3:22.120 in source time. Both audio onsets were within 4.4 ms of their scheduled samples. The section markers kept their source times, and checksums matched for all five stem tracks.
- A Windows setlist opened “Carefree” (97 BPM, 0:26) and “Go” (120 BPM, 4:21) with **Next song**. Both were existing `.iem` files.
- After an app restart, **Resume** restored “Carefree” at 0:09.652 with its loop enabled and click muted. The `.iem` checksum matched the original. This was also verified in the playback-only installation.

“Carefree” by Kevin MacLeod ([source](https://www.incompetech.com/music/royalty-free/index.html?isrc=USUAN1400037)), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The excerpts are shortened and processed.
