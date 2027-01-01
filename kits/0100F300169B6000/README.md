# GRIME: Definitive Edition (`0100F300169B6000`)

- **Engine:** Unity 2021.3.30f1 (IL2CPP) + FMOD on NVN, Nintendo SDK 16.2.6 (`main`, `subsdk0` `NintendoSDK_movie`, `sdk`)
- **Supported build:** `1.3.9` (`v458752`, `main=326ac32516e23370564437435eb05d35`, `subsdk0=220d36873cbb6d5dc39a9a37127ea80d`, `sdk=a5cb2175cad2ca2afdd4c13577dbd079`)
- **Shaders:** 100,500 shaders (95 compute, 648 domain, 3 geometry, 648 hull, 49,555 pixel, 49,551 vertex; 100,489 from `Data/`, 11 from `main`; 49,492 variation pairs; 59 RomFS shader files)

## Profile Notes

- `depth_mode = zero` is set explicitly (`[nvn] depth mode near=0` confirmed on device from frame 1).
- Native 30 fps (`present interval 2`, briefly switching to `1` during transitions/loads).

## Device Run (Devnuts `0.1-bringup`)

- **Device / Driver:** AYN Thor Max (Adreno 740, Android 13 / SDK 33), Turnip `A6xx_A7xx_P1-Fix` (`Mesa 27.0.0-devel git-2648b2059f`, Vulkan `1.4.367`), Devnuts `0.1-bringup` (`3086b5186177`) with unsigned `0100F300169B6000-1.0.0.pnk` (`SHA-256: 65e65d88b6d15911a4c910e45118ab570ecc9476d560a436c2ea7f97419b5f03`)
- **Session:** `18,601` frames across `124` pace windows (`620.2 s` total; `123` windows `>= 15` draws = `615.2 s`; `119` windows `>= 50` draws = `595.2 s`), stopped cleanly by user (`log_digest` reports `cut_short` before teardown trailer)
- **FPS:** `29.8 / 29.9 / 38.8` fps across `42` `log_digest` readings (`24.5 / 29.9 / 37.1` fps across `124` pace windows)
- **Frame times (62 windows of 300 frames, first window 299 samples):** median of window `p50` `33.46 ms` (`33.37–33.47 ms`), median of window `p95` `33.75 ms` (`33.63–34.92 ms`); worst overall `1056.91 ms` (frame `111`, `6.43 s`, startup load), worst post-startup `346.89 ms` (frame `13523`, `453.60 s`, area load); `18,588` on-screen frames counted, `25` dropped, `51` long frames
- **GPU & Memory:** whole-run median GPU busy `p50` `6.1 ms` (`p90` median `6.3 ms`); footprint `1435 / 2094 / 2212 MiB`; GPU memory `464 / 555 / 652 MiB`; alias peak `1.77 GB` (`app_pool` `3.21 GB`); `32` placed-memory give-backs (`0 ms` lock wait); thermal `0 / 0 / 0`
- **Pipelines & Audio:** `293` graphics + `95` compute pipelines (`0` failed, `249` made this run, `154` prewarm keys written to `vk_pipelines.keys`); `0` audio underruns (`0.0 ms` zero-padded) across `166,000` callbacks on stream `#0`; `0` `[RED]` lines

## Not Checked

- Qualcomm system driver and alternate Turnip versions
- External stopwatch game-speed verification
- `profile/smoke.tsv` automated startup route (preliminary `dev` PR; `dev` -> `main` promotion will require `smoke.tsv` or startup video + matching log)
