# Quake (`0100BA5012E54000`)
<!-- games table row: sdk=20 | engine=KEX Engine -->

## Build

The kit builds update 1.9 (`v589824`) with Nightdive Studios' KEX Engine and Nintendo SDK 20.5.28. The main NSO build ID is `6754b00b77346e7b6fec9e843886ad3a`.

The shader split found 77 unique NVN shaders in `switch.kpf` (99 SPIR-V modules, 0.5 MB). Targeted split scanned `switch.kpf` (1/54 RomFS files) and matched the full split byte-for-byte across all generated TSVs. All SPIR-V modules passed `spirv-val --target-env vulkan1.3`. The run confirmed `depth_mode = zero` and matched shader parts from frame 1.

## Device run

On 2026-12-30, the game was built from an unsigned kit in Devnuts `0.1-bringup` (`3086b5186177`) and played on an AYN Thor Max (QCS8550, Adreno 740, Android 13 SDK 33). The driver was `Turnip_A6xx_A7xx_P1-Fix` (Mesa 27.0.0-devel, `git-2648b2059f`). The tested unsigned `.pnk` had SHA-256 `fc8ede6b8c34141109eca8ae7ab9f34e3f6bc8c12aefbbb8dea8335bfc614e4d`. Note: `shaders/base/shader_files.tsv` (targeting `switch.kpf`, verified byte-identical to full split) was added in the PR kit after the device run; all shader tables and `profile/runtime.toml` remained byte-identical.

| Measurement | Result |
| --- | --- |
| Duration and frames | 620.9 s total across 124 pace windows (608.3 s after the 12.57 s initial level load; rendering-window estimate 610.0 s across 122 windows averaging at least 15 draws/frame from 10.9 s through 620.9 s). 37,184 presented frames, 4 dropped. |
| FPS (min / median / max) | 59.6 / 59.8 / 62.4 across 42 digest readings. Across all 124 pace windows, 50.5 / 59.8 / 60.3. |
| Frame time | Median window p50 16.74 ms (16.49–16.77 ms), median window p95 18.39 ms (17.33–21.2 ms), across 124 windows of 300 frames. Worst 859.0 ms at frame 599 (12.57 s, during initial level load: 20.9 MB file read and 384.0 MB pool placement). |
| GPU busy | Median window p50 2.4 ms (0.3–3.7 ms) and median window p90 3.3 ms (0.3–5.0 ms) across 124 pace windows, GPU clock floor 0%. |
| Memory (min / median / max) | Footprint 1272 / 1979 / 1995 MiB, GPU memory 512 / 1059 / 1573 MiB. Thermal status 0 / 0 / 0. |
| Pipelines | 37 graphics, 2 compute, 0 failures, 561 ms creating pipelines, 16 async compiles, and 482 cold-start draws skipped while waiting. Pipeline cache has 22 pipelines / 20 prewarm keys (`vk_pipelines.keys` 5,304 bytes). |
| Audio | 3 underruns (60.0 ms zero-padded) at startup callback window 2000; 0 underruns across the remaining 33 callback windows (4000–68000). |

The log contains six startup `nvnDeviceGetInteger unknown item 0x60` messages. The session ended via `[nxlaunch] stopped by the user`.

### Not checked

Qualcomm's system driver, other drivers, iOS, alternate FPS caps, stopwatch game-speed measurement, and the `profile/smoke.tsv` route. The device run used the earlier unsigned package and the Devnuts bring-up build.
