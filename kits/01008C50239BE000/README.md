# Plants vs. Zombies: Replanted (`01008C50239BE000`)
<!-- games table row: sdk=20.5.17 | engine=Unity 6000.0.52f1 IL2CPP, FMOD -->

Update 1.5.1 (`v393216`). Unity `6000.0.52f1` (IL2CPP) on NVN, with FMOD and Nintendo SDK `20.5.17`. Modules: `main`, `subsdk0` (`NintendoSDK_movie`) and `sdk`.

## Status

Starts and plays on an Adreno 740 with Turnip: menus, name entry, saves, and levels up to the last one of Adventure (5-10, not finished). About 15 minutes in levels, over five runs.

## Tested on

- AYN Thor (Adreno 740, 16 GB, Android 13), Turnip T31v2 (PurpleVK 27.0.0-devel, git-4679de8e41), game 1.5.1, 31 December 2026: kit 1.0.0 built on the device by Peanuts Native 0.2.3 (about 45 s). One run of about 5 minutes, played by hand, menus included. Median 59.6 fps (frame time p50 16.67 ms, worst 284 ms while starting), 36 of 17,988 frames dropped, memory footprint at most 2,966 MiB, GPU memory at most 2,093 MiB, no crash and no `[RED]` line. The player saw nothing wrong.
- The same device, driver and kit, same day, with a second-screen companion running: levels 5-1, 5-8, 5-6, 5-10 and 4-6 in five runs, about 15 minutes in levels. 59.6 fps, memory footprint at most 3,485 MiB, saves loaded after each restart, no crash.
- Not checked: Qualcomm's driver, other GPUs, one long run without a restart, the end of 5-10, minigames, puzzles, survival, co-op.

## Files and shaders

- 2,008 shaders (967 vertex, 971 pixel, 68 compute, 2 geometry); 2,220 SPIR-V modules, all valid for `spirv-val --target-env vulkan1.3`.

## Memory and graphics

- The memory values are taken from the other Unity 6 kits. In the run above the alias region had at most 2.51 GB mapped of 4.375 GB.
- `depth_mode zero`: the log says `depth mode near=0`.
