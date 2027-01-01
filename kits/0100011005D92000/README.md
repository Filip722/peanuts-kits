# Batman: The Telltale Series (`0100011005D92000`)
<!-- games table row: build=1.0.4 | sdk=8.2.1 | engine=Telltale Tool, FMOD | graphics=NVN -->

Update 1.0.4 (`v196608`) over the base game, SDK 8.2.1, **Telltale Tool** and FMOD, rendering with **NVN**. Modules `main` and `sdk`. The Shadows Mode add-on (`0100011005D9306A`) was in the game that was played, and adds no shader.

## Status

Kit 1.0.2 runs on an AYN Thor (Adreno 740, Android 13, Peanuts Native 0.2.3, Turnip v27.0.0-R1): one run of 10 min 29 s from a new game and an empty pipeline cache, at the start of Episode 1. No crash and no fault in sound; a few textures are black for a moment the first time they appear, a few seconds in total. With kit 1.0.0 the prologue was played to its end in a run of 16 min 23 s. In the 1.0.0 and 1.0.1 runs the save was there after closing the game and starting it again.

## Builds

| Module | Build ID |
|---|---|
| `main` | `a3a998af3252d110b748b42541493546` |
| `sdk` | `5fd4f531c1195e9e5510c9e73f22cd39` |

The converter of Peanuts Native 0.2.3 (`packer/patch_nso.py`) rewrites both modules without an error.

## Memory

The memory keys are [nxnative's](https://github.com/seedds/nxnative/tree/main/dm/games/0100011005D92000) (MIT). The NPDM declares no system resource and a 39-bit address space (type 3): `address_space 39` is added here. The game asks for a heap of 3.14 GiB. The modules take 37.55 MiB, so `mem_used` is not set. Memory peak: 1,906 to 2,169 MiB in the four long runs.

## Frame rate

The game asks for two display ticks per frame; `fps_target 60` and `present_interval display`, from nxnative's profile, show one frame per tick. nxnative measured on a Mac that the opening keeps its speed at 60 fps. On the Thor the mean is 59.0 to 59.4 fps with a median frame time of 16.71 ms; the game speed was not measured there, and no change was noticed.

## Shaders

`shader_split.py` (0.2.3) on the update: 62,727 (vertex 6,372, pixel 56,355), 60,687 from `BM_nx_Shaders_mem.ttarch2` and 2,040 from `BAT_nx_ShadersNoirPatch.ttarch2`.

- `pso_manifest.tsv` is nxnative's list for this version, each row cut to the 440 bytes the app reads (the rest was zeros; the app skips the longer rows). Its 1,222 programs hold all 1,188 that the first run on the Thor drew.
- `depth_mode gl`: the game draws with near = -w. Without the row (kit 1.0.1) the app prepared the 1,222 programs for near = 0 and none of them was used.
- `seeds/vk_prewarm.bin` holds the 1,372 pipeline keys of the 1.0.0 run (Turnip). Peanuts Native 0.2.3 does not read the seed of an imported `.pnk` (`DM_PROFILE_SEED=` is empty in the logs), so the results here are without it.

The opening scene from an empty cache, at the same 249 pipelines, one run each:

| Kit | Draws skipped | Pipelines queued | Longest wait |
|---|---|---|---|
| 1.0.0 (no list) | 2,866 | 110 | 1,902 ms |
| 1.0.1 (the list) | 2,076 | 104 | 1,424 ms |
| 1.0.2 (the list and `depth_mode gl`) | 1,731 | 82 | 1,368 ms |

The first start prepares the programs for about 11 s before the first image, later starts do not.

## Saves

The game commits its saves during play, none on closing. The gaps between two saves are uneven: 9 commits in the 1.0.0 run, 13 and 1 in the two 1.0.1 runs, and 1 in the 1.0.2 run, 621 s after the start. What was played since the last one is lost when the game is closed.

## Open

- Everything after the prologue, Shadows Mode, and online features
- The Qualcomm driver, other frame rate caps, and the game speed on Android
- `[RED] vk: color clear of target 1, which is not bound`, once per start: no fault seen with it (nxnative has the same line)
