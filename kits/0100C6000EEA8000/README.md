# Warhammer 40,000: Mechanicus (`0100C6000EEA8000`)
<!-- games table row: sdk=8.3.3 | engine=Unity 2017.4.30f1 IL2CPP | comment=PEANUTS: 30 fps on Turnip A6xx_A7xx_P1-Fix -->

Update `1.4.4` (`v262144`, title ID `0100C6000EEA8000`). Unity `2017.4.30f1` (IL2CPP + FMOD) on NVN with Nintendo SDK `8.3.3`. Modules: `main`, `subsdk0` (`NintendoSDK_movie`), and `sdk`.

## Builds

| Version | Display | `main` build ID | `subsdk0` build ID | `sdk` build ID |
|---|---|---|---|---|
| `v262144` | `1.4.4` | `c37722471fd62741bbe19b1a1c4995bf` | `87a23da43d5578d6bbfe9051522bc961` | `b540b7722bf411f8d8a41e6c1457b73a` |

## Files and shaders

- `shader_files.tsv`: 105 Unity asset files (`105/239` RomFS files scanned in targeted split, matching full split byte-for-byte).
- `28,802` shaders (`38` compute, `13,455` pixel, `15,309` vertex; `28,798` `data` + `4` `main`), translating to `29,306` Vulkan SPIR-V modules (`100%` valid under `spirv-val --target-env vulkan1.3`).
- `depth_mode zero` confirmed at runtime (`[nvn] depth mode near=0`).
- `mem_used 0x7c00000` computed from rewritten `main` + `subsdk0` + `sdk` footprint via `profile_guess.mem_used`.

## Device run

- **Device:** AYN Thor Max (Snapdragon 8 Gen 2 / Adreno 740, 16 GB RAM, Android 13)
- **Driver:** `Turnip_A6xx_A7xx_P1-Fix` (`Mesa 27.0.0-devel git-2648b2059f`, Vulkan `1.4.367`)
- **App:** Devnuts `0.1-bringup` (`3086b5186177`, `peanuts-native-0.2.3-dev`) with unsigned `.pnk` (run predated adding explicit `depth_mode zero`, matching Android's `near = 0` default)
- **Duration:** `630.2 s` (`10.50 min`) across `126` pace windows (`18,588` frames counted, `42` dropped; `~460 s` active 3D scenes plus `~170 s` intro/briefings/menus)
- **Performance (native 30 fps, `interval 2`):** `29.9 fps` digest & pace median; 300-frame window medians `p50 = 33.47 ms`, `p95 = 34.38 ms`; worst frame `1,787.1 ms` (scene load at `316.38 s`, frame `9214`); whole-run median GPU busy `6.70 ms` (`p50`) / `7.30 ms` (`p90`)
- **Memory & thermals:** Footprint `1,828 / 2,166 / 2,339 MiB`, GPU memory `371 / 583 / 772 MiB`, thermal status `0 / 0 / 0`, `0` `[RED]` lines, `8` total audio underruns (`135.0 ms` zero-padded across audio streams `#0/#1/#2`), `199` pipelines built (`161` prewarm keys in `vk_pipelines.keys`)

## Not checked

- Other drivers (Qualcomm system driver), alternate FPS caps, stopwatch game-speed verification, `10+` min strictly post-load active gameplay, and `profile/smoke.tsv`.
