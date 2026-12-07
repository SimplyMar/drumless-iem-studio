# Changelog

## 0.3.0

- Added **Sound Check IEM** to the Output menu. Play short backing, metronome, and voice cue samples at a fixed ceiling of −30 dBFS.
- In Live Split IEM, test the left FOH and right IEM channels individually and check their output peaks. The samples work with no song loaded and in the playback-only installation.

## 0.2.2

- First public Windows installer. Downloads All-In-One checkpoints as ordinary files so setup works on Windows volumes where the Hugging Face cache cannot create usable links.

## 0.2.1

- Added a Windows installer with automatic local AI and tool provisioning, a playback-only option, a Start menu shortcut, and a runtime repair command.
- The Python worker uses the installed media tools without requiring a system PATH change.
- Published the project guide, screenshots, sample session, sample mix, and an editable demo.

## 0.2.0

- Added portable sessions that restore rendered audio, playhead, loop, mixer, and markers without rerunning analysis.
- Moved Session, Settings, and Activity into the main window's menus.
- Moved Windows audio device enumeration to a background thread so Output opens immediately.

## 0.1.0

- First Windows build with CUDA stem separation, click and spoken cues, IEM routing, output selection, and REAPER export.
