# Shovel Knight Dig (`0100B62017E68000`)
<!-- games table row: build=2.0.3 | sdk=14.3.0 | engine=Unity 2021.3.4f1 IL2CPP, FMOD | graphics=NVN -->

Update 2.0.3 (`v458752`), SDK 14.3.0, **Unity 2021.3.4f1** (IL2CPP), rendering with **NVN**. Modules `main`, `subsdk0` (NintendoSDK_movie) and `sdk`. The update carries the whole RomFS.

## Status

Kit 1.0.1 runs on an AYN Thor Max (Adreno 740, Android 13, Peanuts Native 0.2.3, Turnip v27.0.0-R1): about 14 minutes of play, to the end of the second level, in a run of 15 min 14 s, then a short second run. No crash and no fault seen in picture or sound; median frame time 16.7 ms at 60 fps. The save was there after closing the game and starting it again. Kit 1.0.0 played 10 minutes before that, to the end of the first level.

## Builds

| Module | Build ID |
|---|---|
| `main` | `c2a154055becd74995dbd10c47e74152` |
| `subsdk0` | `c781dd63daf0ddcdb9975da50a198f93` |
| `sdk` | `2aef2cffb104ee7c9e212fd2f4c731e9` |

The converter of Peanuts Native 0.2.3 (`packer/patch_nso.py`, `v0.2.3-1`) rewrites all three modules without an error.

## Memory

The memory keys are [nxnative's](https://github.com/seedds/nxnative/tree/main/dm/games/0100B62017E68000) (MIT). There, without a cap, the SDK's StandardAllocator reserved 3.14 GiB of the 4.375 GiB alias region and the game crashed on the way to the title screen; `stdalloc_cap 0x60000000` (1.5 GiB) fixed it, and kit 1.0.0 had it. nxnative's run made no `SetHeapSize` call, so `mem_used` is not set.

On the Thor the high-water mark of the 4.375 GiB alias region reached +4.26 GB in 11 minutes, so 1.0.1 states the NPDM's 39-bit address space (`main.npdm` META +0xc = 0x37, type 3): `address_space 39`, the Switch's 64 GB alias region. The cap is left out there: the allocator's 3.14 GiB fits. With 1.0.1 the mark reached +6.01 GB of the 64 after 6 min 38 s and stayed there to the end of the 15 minute run, with at most 1.76 GB mapped.

## Frame rate

The game's own pacing is kept: no `present_interval` and no `fps_limit`.

## Shaders

`shader_split.py` (0.2.3) on the update: 3,346 (compute 105, geometry 1, pixel 1,622, vertex 1,618); 3,335 under `Data`, 11 in `main`.

## Save

`SaveManager.SaveImmediate` writes the file, closes it and calls `nn::fs::Commit` at once (read in the code; the log shows 17 commits in the long run).

## Movies

Two H.264 movies in `Data/sharedassets0.resource`, 2080x1376 (30 and 60 fps, Constrained Baseline, levels 5.0 and 5.1), with AAC sound. The Thor decoded both.

## Open

- Pauses of about 1 second now and then (1,168 ms while loading, then 985 and 975 ms), with the main and loading threads busy. The cause is not known
- The Qualcomm driver, other frame rate caps, and everything after the second level
