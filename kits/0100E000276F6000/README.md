# The Wolf Among Us Remastered

- Title ID: `0100E000276F6000`
- Build: 1.0.0 (v0), SDK 22.2.5, Telltale Tool on NVN. The 1.0.1 update is not covered: it needs its own shader tables.
- Shaders: 4,761, all from `Fables_nx_base_Shaders.ttarch2`, split with `packer/shader_split.py` of peanuts-native `dev` at `3086b5186`
- Memory layout, modules and depth mode: taken from [nxnative](https://github.com/seedds/nxnative)'s 1.0.1 profile (MIT, see `profile/NXNATIVE-LICENSE.txt`)

## Status

Runs on an AYN Thor Max (Adreno 740, Android 13, Peanuts Native 0.2.3, Turnip v27.0.0-R1): about 15 minutes of play in one run of about 26 minutes, to the start of the second chapter, no crash and no fault seen besides the save, median game frame 16.9 ms at the default cap of 60, with frame generation on (LSFG x2).

Kit 1.0.0 died at startup: the modules take 70 MiB, more than the default 64 MiB, and the heap request was refused. Kit 1.0.1 sets `mem_used` to `0x4a00000`, and the game starts.

## Known issue: progress is lost with Stop the game

The save folder stayed empty and the log has no `save commit` line. The game writes its save when it receives the exit request (message 4), which 0.2.3 does not send. Same symptom as peanuts-native issue #3023; peanuts-native PR #3668 adds the request but was not tested with this game.

## Open

- Other drivers, the Qualcomm driver included
- Play without frame generation, and caps other than 60
- A prewarm seed
