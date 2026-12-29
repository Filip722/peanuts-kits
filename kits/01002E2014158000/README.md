# FINAL FANTASY III (Pixel Remaster) (`01002E2014158000`)

SQUARE ENIX CO., LTD. **Unity 2020.3.37f1** (`Data/globalgamemanagers`), rendering with **NVN**. SDK 14.3.0 (`nnSdk-14_3_0`, from the modules and the log). Modules `main`, `subsdk0` and `sdk`; `subsdk0` and `sdk` are the builds of [FINAL FANTASY (Pixel Remaster)](../01000EA014150000/README.md#builds).

## Status

**Playable at about 60 fps on a Turnip driver, up to the airship so far.** `game.tsv` and the shader tables are the generated ones; the memory keys and `romfs_marker` were set by hand.

## Tested on

Retroid Pocket 6 (Adreno 740, Android 13), Turnip (PurpleVK 26.3.0-devel, git-62ac221a33), the game at v196608.

- 2026-12-29, kit 1.0.0, app 0.2.3-dev: played up to getting the airship. 64,804 frames (about 18 minutes, 14.7 from the first save to the last), median 59.8 fps, frame time p50 16.73 ms, footprint up to 1,901 MiB, no `[RED]` line. The footprint rose through the run, more slowly near its end.
- 2026-12-01, app 0.1.9-dev with the same settings in the app's own profile: 30,288 frames, median 59.9 fps, footprint up to 1,669 MiB.

## Builds

| Module | Build ID |
|---|---|
| `main` | `a2fd98846a80b5918dab52822ad807ae` |
| `subsdk0` | `c781dd63daf0ddcdb9975da50a198f93` |
| `sdk` | `2aef2cffb104ee7c9e212fd2f4c731e9` |

The kit is for v196608, display version 1.2.0.

## Shaders

- `shader_split.py` found 1,791 programs: 56 compute, 1 geometry, 869 pixel, 865 vertex.
- No prewarm seed is recorded, so a first start makes its pipelines on the frame path.

## Memory

`mem_reserve 0x440000000`, `mem_alias 0x400000000`, `mem_stack 0x28000000`, `app_pool 0xCD500000` and `sys_resource 0x1000000` are FINAL FANTASY's values, unchanged here. The generated defaults (4.375 GB alias, 256 MB stack) crashed [FINAL FANTASY](../01000EA014150000/README.md#memory) on area loads.

## Found on this game

- `romfs_marker` is this game's largest music bundle. The generated marker, `ff6_battle_effect_assets_all.bundle`, ships with all six games.

## Open

- Qualcomm's driver was not run.
- A later update, v262144 (2025-10-08), is listed but was not dumped, so its build IDs are not known.
