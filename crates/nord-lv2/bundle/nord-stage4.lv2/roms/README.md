# roms/

Put the **Nord OS update file** here — the file Clavia publishes for updating a Nord Stage 4.
The Windows updater (`.exe`) is the usual one and works as it is; `.zip`, `.bin` and `.dmg` are
read too. The first file found, in alphabetical order, is the one used.

Without it the synth layers play a placeholder wavetable; everything else works.

This file is Nord's, not ours: it is never committed (D20, D22) and `.gitignore` keeps this
folder's contents out of git.

Precedence: `$NS4_WAVE_TABLES` beats this folder, which beats the path `ns4 firmware set` saved
on the machine. Put it here and `rsync` carries it to the pi-Stomp, the Zynthian and PiPedal
together with the plugin.
