# PreMix.WBSps.ca

The **PRE-MIXERS** rack of the Ward-Beck XTM (the footer's MIX drop-up): two M457 Pre-Mixer modules and the M457A
Pre-Mixer Master, after the Ward-Beck modules (1975|8). An M457 is a 4 × 2 pre-mixer: four inputs, each with its
SENSITIVITY and MIXER LEVEL and two assign keys onto the A and B summing buses; the M457A takes the mix or an
EXTERNAL input to its MASTER LEVEL. Six N-channel flows, `wbs-premix-…`.

## Layout

The face and the engine go together, one repo:

| | |
|---|---|
| `web/` | the XTM face, mounted in [XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca) as `PreMix.WBSps.ca/` |
| `rust/` | the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) plugin (crate `wbs-premix`, `/api/premix`), mounted in the Tap as `modules/PreMix.WBSps.ca/` and built in its workspace (it plugs into the Tap's `plugin/` contract) |

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (1@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
