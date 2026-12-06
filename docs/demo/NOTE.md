# Demo and render

The 17-second demo follows one IEM mix from count-in through output routing and saving the session. The waveforms, menu options, and mix came from the Windows app. The opening amber line and the camera moves are editorial animations over actual screen captures. Read the [storyboard](STORYBOARD.md) for the purpose and timing of each beat.

To render the editable composition from the repository root:

~~~powershell
npm exec --yes --package=hyperframes@0.10.15 -- hyperframes render docs/demo --strict --no-browser-gpu -o Drumless-IEM-Studio-Demo.mp4
~~~

The published MP4 has 510 frames at 1920×1080 and 30 fps. The audio measures −16.9 LUFS integrated and −1.7 dB true peak. The two quiet gaps between count and backing are in the practice mix. Frame analysis found no run of more than three blank frames and measured a 1.10-second ending hold. HyperFrames reported zero errors in lint and runtime validation. The motion design lint passed all 14 checks across 26 sampled frames.

Across the contact sheet, the amber playhead first crosses the count-in lane, then the full arrangement and mixer settle into view. The next crops show the Output menu, the two Live Split channel labels, and the Save and Open entries. The end frame holds the wordmark over the dimmed studio. The fine print inside the actual Windows menus reads best at full resolution.

“Carefree” by Kevin MacLeod ([original track](https://www.incompetech.com/music/royalty-free/index.html?isrc=USUAN1400037)), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The soundtrack uses an excerpt processed into a drumless mix with click, voice count-in, and a fade.
