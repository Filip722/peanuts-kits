# Danganronpa: Trigger Happy Havoc Anniversary Edition (`0100812014172000`)
<!-- games table row: sdk=10.4.1 | engine=Unity 2020.1.17f1 IL2CPP, FMOD, NintendoSDK_movie -->

US release, update 1.0.1 (`v65536`). Nintendo SDK 10.4.1, Unity 2020.1.17f1 (IL2CPP) on NVN, FMOD for audio, and `NintendoSDK_movie` (`subsdk0`) for video playback. Modules: `main`, `subsdk0`, and `sdk`.

## Status

Current: plays at 60 fps on Adreno 740 (Turnip 27.0.0-T31v2 and Qualcomm 512.676.1 system driver) and Xclipse 940 (RADV Mesa 27.0.0) with working intro movies, dialogue, exploration, audio, and saves, and no visual defects observed.

## Tested on

2026-12-30, Peanuts Native 0.2.3, update 1.0.1 (`v65536`, build ID `7D420713882DDB2AE2BC95C51822BC9800000000000000000000000000000000`):

| Device | Driver | Result |
|---|---|---|
| Samsung Galaxy Tab S9 (Snapdragon 8 Gen 2, Adreno 740, 8 GB, Android 17 / SDK 37) | Turnip 27.0.0-T31v2 (`Turnip_Adreno_Driver_T31v2_Mr_Purple_666_`) | 11.7 minutes (42,000 frames) through the opening movie, menus, 3D/2D exploration, dialogue, and saving; steady 60.0 fps (frame p50 16.67 ms, p95 17.41 ms, on-screen p99 16.67 ms, GPU busy median 5.2 ms), peak footprint 1,198 MiB, 4 save commits, 306,000 audio callbacks with 0 underruns, thermal status 0 (headroom 0.46-0.62), no visual defects |
| Samsung Galaxy Tab S9 (Snapdragon 8 Gen 2, Adreno 740, 8 GB, Android 17 / SDK 37) | Qualcomm 512.676.1 (system driver) | 13.6 minutes (48,900 frames) through two movies, menus, exploration, dialogue, and saving; median 60.0 fps (frame p50 16.68 ms, p95 17.38 ms, on-screen p99 16.67 ms, GPU busy median 5.0 ms), peak footprint 885 MiB, 3 save commits, 218,000 audio callbacks with 0 underruns, thermal status 0 (headroom 0.55-0.63), no visual defects |
| Samsung Galaxy S24 FE (Exynos, Xclipse 940, Android 17 / SDK 37) | RADV Xclipse (`Mesa 27.0.0-devel-lto`, `git-1fb017bd6f`) | 13.2 minutes (47,589 frames) through movies, menus, exploration, dialogue, and saving; steady 60.0 fps (55.8-60.4 fps across all 159 samples, frame p50 16.67 ms, on-screen p99 16.94 ms, GPU busy median 4.4 ms), peak footprint 758 MiB, 11 save commits, 398,000 audio callbacks with 0 underruns, thermal status 0 (headroom 0.69-0.75), no visual defects |

Note: on the first video frame, the Android H.264 MediaCodec decoder logs one `[RED]` line reporting an 835,520-byte buffer smaller than its initial stride 1024 format, then immediately renegotiates to stride 960 and plays the movie cleanly with no visual defects on all three drivers.

## Builds

| Version | `main` | `subsdk0` | `sdk` |
|---|---|---|---|
| 1.0.1 (`v65536`) | `7d420713882ddb2ae2bc95c51822bc98` | `84e50460493a12f26100e5150fbff271` | `d9add76fc264863d85fbbd1d70076c76` |

## What it needs

No code cuts or custom runtime overrides.

| Setting | Why |
|---|---|
| `mem_reserve 0x140000000`, `mem_alias 0x118000000` | survey layout for virtual address memory; mapped up to 1.51 GB of the 3.21 GB application pool during testing |
| `sys_resource 0x1000000`, `address_space 39` | from the NPDM (16 MiB system resource, 39-bit address space) |
| `mem_used 0x6400000` | rewritten `main` + `subsdk0` + `sdk` take ~86 MiB (`0x55e0000`); 100 MB gives safe headroom |

## Shaders

905 shaders (435 vertex, 432 pixel, 37 compute, 1 geometry): 894 Unity `Shader` / `ComputeShader` objects in 7 files under `Data/` (`shader_files.tsv`, read via `unityfs.py`'s Unity 2020.1 layout) plus 11 GLSLC outputs in `main`. Targeted split matches the full split byte for byte. All 997 translated SPIR-V modules pass `spirv-val --target-env vulkan1.3`.

## Open

- Base version 1.0.0 (`v0`) and full playthrough / class trial verification.
- `vk_pipelines.keys` seed export.
