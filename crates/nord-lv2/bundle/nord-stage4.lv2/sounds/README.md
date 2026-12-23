# sounds/

Put your **sound archives** here:

- `.ns4b` — a full backup of a Nord Stage 4 (the factory restore file is about 3 GB)
- `.ns4pbundle` — a Nord Sound Manager bundle (programs plus the sounds they use)

Sorted by name, the first archive is the primary bank and every other one is merged into the
catalog, the way "Merge bank" does in the app. So a factory `.ns4b` plus a few `.ns4pbundle`
packs all show up together.

Loose `.npno` pianos and `.nsmp4` samples are **entries inside** those archives, not files the
plugin opens: one dropped here on its own is ignored. Import it into a bank with
`nord-manager` first, or keep it in the bundle it came in.

It gives the panel its pianos and sample-synth sounds. Without it the engine still plays, with
the sounds it can synthesise itself.

Never committed; `.gitignore` keeps this folder's contents out of git.

Precedence: `$NS4_LIBRARY` beats this folder, which beats the path `ns4 library set` saved on
the machine.
