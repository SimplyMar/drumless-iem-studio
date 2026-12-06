# Drumless IEM Studio

## Reference decisions

- [Teenage Engineering OP–1 field](https://teenage.engineering/products/op-1) and [TP–7](https://teenage.engineering/products/tp-7) inform the matte finish, warm neutral lettering and visibly distinct transport keys.
- [Ableton Live 12 Arrangement View](https://www.ableton.com/en/live-manual/12/arrangement-view/) informs the shared bar ruler, aligned lanes and full-height playhead.
- [Logic Pro Stem Splitter](https://support.apple.com/en-mn/guide/logicpro/lgcp61bae908/mac) and [Moises Studio](https://moises.ai/newsroom/product-announcements/moises-launches-studio-collaborative-workspace/) inform instrument labels, a single import flow and immediate access to separated tracks.
- [FabFilter Pro-Q 4](https://www.fabfilter.com/help/pro-q/using/analyzer) informs measured display scales and restrained grids. [Allen & Heath CQ MixPad](https://www.allen-heath.com/hardware/cq/cq-mixpad/) informs channel faders, meter placement and clear output assignment.

## Layout and controls

Use one native main window, initially 1320 × 790 logical pixels, with a minimum size of 1060 × 740. A narrow header contains the product name, open/export commands and settings. An inset transport strip puts Play, Stop and Loop on the left, tabular timecode and bar/beat in the middle, and explicit Stereo Practice / Live Split routing on the right. The center section gives the arrangement the full width and an aligned 184 px track header column. The mixer occupies a fixed-height lower deck. A status line carries processing, output and shortcut information.

The empty arrangement shows an import form with a YouTube URL and a native file picker. While processing, the form yields to a named stage and live worker output. A failure keeps the source and displays the actual failed step and diagnostic. The arrangement displays measured waveforms, a single time axis, downbeat ticks, colored section flags and separate cue marks. Click to seek, drag flags to reposition them, and double-click or use the marker toolbar to edit. All times in the arrangement include the visible pre-song count-in. The loop uses the transport position for A and B and shades its selected span. Per-channel vertical travel controls level. Mute, solo, peak dBFS and a persistent channel color sit beside each fader. Music can be expanded into its three child stems while retaining a group gain. In split mode drums, click and cues go only to the right; the left carries the mono backing bus.

## Visual specification

| Role | Specification |
| --- | --- |
| Chassis / deck / plot | #191A1C / #232427 / #141517 |
| Hairline / grid | #35373B / #292B2E |
| Primary / secondary text | #F4F0E7 / #B9B6AE |
| Transport / selected control | #F5C272 with #1A1713 lettering |
| Music / drums / click / cues | #83C8AA / #E99882 / #F5C272 / #A7B8E1 |
| Error / clipping | #FF9A87 |
| Type | Native proportional UI text at 13–15 px, product name 21 px, built-in monospace at 27 px for time and 12 px for readouts |
| Shape and spacing | 4 px control corners, 1 px rules, 8 px spacing rhythm, 16 px deck inset |

The plot uses the track colors only for audio and markers. Signals and numbers are always computed from actual media or the audio callback. Shape, labels and numeric readouts accompany state colors. Space plays or pauses, left/right seek, and M/S act on the selected strip. Standard controls support keyboard focus.

## Implementation and checks

1. Native eframe/egui (Glow) gives Rust direct control over window, focus, plots and render scale. CPAL owns Windows output. Compile with the checked MSVC toolchain.
2. Rust owns import, caching, processes, DSP, rendering and export. Use yt-dlp + FFmpeg for ingestion. Use uv with Python 3.12 and CUDA PyTorch for upstream Demucs, All-In-One and Beat This!, plus Piper for English speech. The official published weights and preprocessing fit this route directly; CUDA ONNX Runtime alone supplies neither the model exports nor the preprocessing. Test the worker on the installed GPU and reuse its downloaded model files for offline runs.
3. Verify source ingestion, measured beat and section timestamps, sample alignment, loop and channel isolation. Verify the seven WAVs and reopen the exported project in Reaper.
