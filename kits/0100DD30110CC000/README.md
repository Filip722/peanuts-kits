# Exit the Gungeon (`0100DD30110CC000`)
<!-- games table row: sdk=9 | engine=Unity -->

## Build

The kit builds update 2.1.4 (`v327680`) with Unity 2018.4.16f1 (IL2CPP), Wwise, and Nintendo SDK 9.4.1. The main NSO build ID is `ffb26fde1774784a848423a13ad03862`.

The shader split found 16,785 unique NVN shaders (50 compute, 68 domain, 68 hull, 8,053 pixel, 8,546 vertex; 16,780 data + 5 main; 1 variation pair) across 16 of 35 RomFS files (17,759 SPIR-V modules, 58.2 MB). Full split completed in 4.99 s; targeted split scanned those 16 RomFS files in 4.47 s and matched the full split byte-for-byte across all generated TSVs. All 17,759 SPIR-V modules passed `spirv-val --target-env vulkan1.3`. The run confirmed `depth_mode = zero` (`near = 0`; the device run predated adding explicit `depth_mode = zero` to `profile/game.tsv`, which matches Android's default `near = 0` behavior).

## Device run

On 2026-12-31, the game was built from an unsigned kit in Devnuts `0.1-bringup` (`3086b5186177`) and played on an AYN Thor Max (QCS8550, Adreno 740, Android 13 SDK 33). The driver was `Turnip_A6xx_A7xx_P1-Fix` (Mesa 27.0.0-devel, `git-2648b2059f`). The tested unsigned `.pnk` had SHA-256 `610fee07cd02bdb8a94c7b8c7c381944e4c0cfd0e72b8edc207721ed84834234`.

| Measurement | Result |
| --- | --- |
| Duration and frames | 698.3 s total across 139 pace windows (5.0–8.2 s each; rendering-window estimates: 693.3 s at `>=40` draws/frame, 585.1 s at `>=80` draws/frame). 41,386 presented frames counted (up to frame 41,237 in pace windows / 41,400 in timing), 27 dropped. |
| FPS (min / median / max) | 10.3 / 59.8 / 62.9 across 47 digest readings. Across all 139 pace windows, 29.3 / 59.8 / 60.3. |
| Frame time | Median window p50 16.74 ms (16.70–16.77 ms), median window p95 17.34 ms (17.05–26.60 ms), across 138 windows reported at 300-frame intervals. Worst 3428.6 ms at frame 6417 (115.55 s, during a run/scene load transition); next worst 1799.4 ms at frame 14947 (260.54 s). |
| GPU busy | Median window p50 4.3 ms (0.6–5.5 ms) and median window p90 4.4 ms (2.4–5.7 ms) across 139 pace windows, GPU clock floor 0%. |
| Memory (min / median / max) | Footprint 1060 / 1885 / 1911 MiB, GPU memory 334 / 376 / 803 MiB. Thermal status 0 / 0 / 0. |
| Pipelines | 235 graphics, 50 compute, 0 failures, 2400 ms creating pipelines, 106 async queued / 103 made, and 383 cold-start draws skipped while waiting. Pipeline cache has 176 pipelines / 126 prewarm keys (`vk_pipelines.keys` 33,288 bytes). |
| Audio | Stream `#0` had 2 underruns (35.0 ms zero-padded) in startup callback window 2000 and 0 underruns across the remaining 37 callback windows (4000–76000). |

Zero `[RED]` errors were logged. The session ended via `[nxlaunch] stopped by the user` (reported as `cut_short` by `log_digest.py`).

### Not checked

Qualcomm's system driver, other drivers, iOS, alternate FPS caps, stopwatch game-speed measurement, independent post-load active-gameplay timing, re-testing with explicit `depth_mode = zero` in the final package, and the `profile/smoke.tsv` route. The device run used the unsigned package and the Devnuts bring-up build.
