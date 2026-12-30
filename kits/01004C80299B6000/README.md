# Look Outside (`01004C80299B6000`)
<!-- games table row: build=1.0.0 | sdk=22.2.0 | engine=MP2 Games RPG Maker MZ (QuickJS) | graphics=NVN -->

Version 1.0.0 (`v0`), SDK **22.2.0** (`nnSdk-22_2_0`, `NintendoSDK_NVN-22_2_0`). An RPG Maker MZ game ported to Switch by MP2 Games on their native C++ / QuickJS / NVN runtime (`main` and `sdk` only; no `subsdk*`, no JIT).

The RomFS holds loose PNG/Ogg/JSON assets, QuickJS bytecode (`full.bin`, `atoms.dat`, `full.js`), and `Assets.dat`, which contains all 30 precompiled GLSLC NVN shaders (22 pixel, 8 vertex) uncompressed.

## What it needs

| Setting | Where | Why |
|---|---|---|
| `modules main sdk` | [`profile/game.tsv`](profile/game.tsv) | Only `main` and `sdk` are present |
| `sys_resource 0x0`; `mem_reserve 0x100000000`, `mem_alias 0x10000000`, `mem_stack 0x10000000`, `app_pool 0xCD500000`, `mem_used 0x6400000`, `address_space 39` | [`profile/game.tsv`](profile/game.tsv) | The NPDM declares a 39-bit address space and 0 MB system resource; `nninitStartup` sizes its heap as `app_pool - used_memory`. The rewritten modules take ~94 MB (`0x5e00000`), so `mem_used 0x6400000` (100 MB) prevents `SetHeapSize` from exceeding `app_pool` |

## Shaders

- **30 NVN shaders** (22 pixel, 8 vertex; 33 SPIR-V modules, all valid for `spirv-val --target-env vulkan1.3`), all located in `Assets.dat` (`shaders/base/shader_files.tsv`). Targeted split matches the full split byte for byte.

## Tested on Android

Tested on **Samsung Galaxy Tab S9 (SM-X710, Snapdragon 8 Gen 2, Adreno 740, 8 GB, Android 17 / SDK 37)** with Peanuts Native 0.2.3:

- **Turnip 27.0.0-T31v2:** 10.7 minutes (38,400 frames) covering save loading, exploration, and turn-based combat. Steady **60.0 fps** (frame time p50 16.66 ms, p95 16.83-17.08 ms, on-screen p99 16.67 ms, GPU 2.5-4.7 ms at 220 MHz, ~40 C, peak footprint ~1,048 MiB). Clean audio (170,000 callbacks, 0 underruns), working saves (28+ commits), no visual glitches.
- **Qualcomm 512.676.1 (system driver):** 10.2 minutes (36,900 frames) covering save loading, exploration, and combat. Steady **60.0 fps** (frame time p50 16.66 ms, p95 17.07-17.17 ms, GPU 2.7-10.25 ms at 220-295 MHz, peak footprint ~1,221 MiB). Clean audio (164,000 callbacks, 0 underruns), no visual glitches.

## Open

- `vk: DrawTexture (op 51) is not on Vulkan yet: skipped from now on` is logged once when `Bitmap.snap` runs; no visible defect was seen during title, menus, exploration, or combat.
