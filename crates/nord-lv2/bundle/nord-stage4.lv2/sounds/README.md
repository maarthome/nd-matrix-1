# sounds/

Put your **sound bank** here: a `.ns4b` backup of a Nord Stage 4 (the factory restore file is
about 3 GB). The first `.ns4b` found, in alphabetical order, is opened.

It gives the panel its pianos and sample-synth sounds. Without it the engine still plays, with
the sounds it can synthesise itself.

Never committed; `.gitignore` keeps this folder's contents out of git.

Precedence: `$NS4_LIBRARY` beats this folder, which beats the path `ns4 library set` saved on
the machine.
