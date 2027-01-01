# The Stanley Parable: Ultra Deluxe (`010029300E5C4000`)

Switch update `1.10` (`v458752`) uses Unity 2019.4.33f1 IL2CPP, Nintendo SDK 13.3.2, NVN and FMOD. It contains 31 H.264 MP4 files and loads `main`, `subsdk0` (`NintendoSDK_movie`) and `sdk`.

## Status

Update 1.10 was playable in the cold-cache Devnuts run at a 60 Hz target. The runtime reported near=0 with `depth_mode zero` in the profile.

The full shader split found 78,496 shaders, 6 variation pairs, 53,332 PSO pairs and 67 entries in `shader_files.tsv`. The targeted split read 67 of 883 RomFS files and matched all four output tables byte for byte. The macOS host packer rewrote all three modules, translated all 78,496 shaders, and validated all 80,810 emitted SPIR-V modules with `spirv-val --target-env vulkan1.3`.

## Tested on

AYN Thor Max (QCS8550, Adreno 740, Android 13 SDK 33), Devnuts `0.1-bringup` (`3086b5186177`) with an unsigned `.pnk`. The driver was `Turnip_A6xx_A7xx_P1-Fix` (Mesa `27.0.0-devel git-2648b2059f`).

| Measure | Device run |
| --- | --- |
| Session | 10.44 min (626.3 s across 125 pace windows of 5.0–5.7 s), through frame 36,658 with 79 drops |
| Frame rate | 59.8 fps median (35.1–60.7 fps across 42 log digest readings), 32.8–59.8 fps across the 125 pace windows |
| Frame time | Median window p50 16.74 ms (16.51–16.87 ms) and median window p95 18.97 ms (17.85–39.49 ms), across 122 timing windows (299 frames in the first, 300 thereafter). Cold-start maximum 1,364.53 ms in the first window (frame 236, 7 s). |
| GPU busy | Median window p50 3.00 ms (0.3–5.1 ms) and median window p90 3.10 ms (maximum 5.5 ms), across all 125 pace windows |
| Memory | Footprint 1,666 / 2,643 / 2,786 MiB and GPU memory 329 / 566 / 1,011 MiB (min / median / max). Alias mapping peaked at 2.51 GB with a 3.21 GB app pool. |
| Thermal status | 0 / 0 / 0 (min / median / max) |
| Pipelines | 397 graphics and 20 compute, 0 failed. `vk_pipelines.keys` contained 210 prewarm keys. The log had 0 `[RED]` lines. |

## Builds

| Switch update | `main` | `subsdk0` | `sdk` |
| --- | --- | --- | --- |
| `1.10` (`v458752`) | `b115edf28dee2c46aa2d647a800aa65f` | `a8cb97803f7f442a3b6cce1c7cd4ee4a` | `357efc198e728cb5d55265aff304f03c` |

## Not checked

- Qualcomm system driver and non-60 FPS caps.
- Automated `profile/smoke.tsv` route and stopwatch game-speed check.
- Time spent in active play after the first scene.
