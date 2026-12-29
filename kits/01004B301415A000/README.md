# FINAL FANTASY IV (Pixel Remaster) (`01004B301415A000`)

SQUARE ENIX CO., LTD. **Unity 2020.3.37f1** (`Data/globalgamemanagers`), rendering with **NVN**. SDK 14.3.0 (`nnSdk-14_3_0`, from the modules and the log). Modules `main`, `subsdk0` and `sdk`; `subsdk0` and `sdk` are the builds of [FINAL FANTASY (Pixel Remaster)](../01000EA014150000/README.md#builds).

## Status

**Playable at about 60 fps on a Turnip driver, up to the overworld so far, but the loading screen after New Game can take about two minutes** ([Found on this game](#found-on-this-game)). `game.tsv` and the shader tables are the generated ones; the memory keys and `romfs_marker` were set by hand.

## Tested on

Retroid Pocket 6 (Adreno 740, Android 13), Turnip (PurpleVK 26.3.0-devel, git-62ac221a33), the game at v262144.

- 2026-12-29, kit 1.0.0, app 0.2.3-dev: played from New Game to the overworld and saved, about 7 minutes of it after the player first had control. 42,196 frames (about 14 minutes), median 59.9 fps, frame time p50 16.7 ms, footprint up to 2,118 MiB and level for most of the run, no `[RED]` line. The loading screen after New Game took about two minutes, the longest frame 32.5 s.
- 2026-12-01, app 0.1.9-dev with the same settings in the app's own profile: 2,688 frames only (under a minute), median 54.8 fps, footprint up to 1,427 MiB. No `[RED]` line beyond the expected stubs. How far the game was played is not in the log.

## Builds

| Module | Build ID |
|---|---|
| `main` | `820f132913929855e52b88c24d6aef22` |
| `subsdk0` | `c781dd63daf0ddcdb9975da50a198f93` |
| `sdk` | `2aef2cffb104ee7c9e212fd2f4c731e9` |

The kit is for v262144, display version 1.2.0.

## Shaders

- `shader_split.py` found 1,905 programs: 56 compute, 1 geometry, 926 pixel, 922 vertex.
- No prewarm seed is recorded, so a first start makes its pipelines on the frame path.

## Memory

`mem_reserve 0x440000000`, `mem_alias 0x400000000`, `mem_stack 0x28000000`, `app_pool 0xCD500000` and `sys_resource 0x1000000` are FINAL FANTASY's values, unchanged here. The generated defaults (4.375 GB alias, 256 MB stack) crashed [FINAL FANTASY](../01000EA014150000/README.md#memory) on area loads.

## Found on this game

- `romfs_marker` is this game's largest music bundle. The generated marker, `ff6_battle_effect_assets_all.bundle`, ships with all six games.

- **Open: the loading screen after New Game can take about two minutes** (2026-12-29, app 0.2.3-dev). 27 guest threads, the main thread and the IL2CPP thread pool workers among them, wait on one lock while the GPU is idle. With `PN_LOCK_SPIN=50` in the game's environment the same start had no frame over 0.3 s (one start). A kit cannot set that yet: the profile key is proposed in igawa6/peanuts-native#3974. The run of 2026-12-01 did not stall.

## Open

- Qualcomm's driver was not run.
- A later update, v327680 (2025-10-08), is listed but was not dumped, so its build IDs are not known.
