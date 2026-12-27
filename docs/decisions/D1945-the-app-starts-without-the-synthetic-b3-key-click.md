### D1945. The app starts without the synthetic B3 key click

- **Status:** proposed 2026-12-27 (headless tests and level measurements; not yet judged by ear).
- **Decided by:** Claude Code session on the owner's "Fix You" report, for review by the repo owner.
- **Context:** The native B3 paths play a 2.5 ms noise burst on key-down and key-up. The firmware has no noise source (D1619). A program loaded in v0.1.19 had a click far above anything in a hardware recording of it: in 2 to 8 kHz the loudest 10 ms is about 6 to 12 dB under the RMS with the burst and about 39 dB under without it.
- **Decision:** `standalone_options` starts the B3 model without the burst (`FirmwareOptions::b3_click_burst`). `--organ-key-click on` and `--legacy-all` keep it. The engine, `ns4 render-patch`, the plugin and the other organ models are unchanged.
- **Why:** The app is what is compared with the instrument by ear. Changing the engine default would move the golden renders and the click-stress baseline and cut the firmware Leslie tail.
- **Alternatives:** Start the app with `--b3-processor on` (needs the OS update file); port the firmware's unsmoothed weight step; keep the burst at a lower level (no source for the level).
- **Impact:** The app differs from the renderers and the plugin here. B3 Click Level has no effect in the app on the native B3 paths. The firmware Leslie tail is cut after note off when the burst is off. D345 recorded a hardware clip brighter than native without the click, and D1619 one with a measured click; the owner decides.
