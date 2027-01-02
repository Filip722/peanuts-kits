# Vampire Crawlers (010040502453E000)

## Status

Supported on device (`v1.5.1` / `262144`, Unity `6000.0.62f1` IL2CPP, SDK `20.5.19`, NVN).

## Tested on

- **Device:** AYN Thor Max (Adreno 740, Android 13 / SDK 33, `Turnip_A6xx_A7xx_P1-Fix`, Mesa `27.0.0-devel git-2648b2059f`)
- **App build:** `Devnuts` (`0.1-bringup`, `3086b5186177`), cold shader/pipeline cache
- **Session:** `36,431` frames (`36,274` counted across 121 × 300-frame windows, `80` dropped), `615.0 s` across `123` pace windows (`115/123` `>=15`-draw windows = `575.0 s`), stopped by user (digest reports `cut_short`)
- **Performance:** Locked 60 FPS (`59.7 fps` median, `min 47.0 / max 60.4`), `p50/p95 16.71 / 18.84 ms`, GPU busy `3.4 / 3.4 ms` median, worst frame `915.1 ms` (frame `4219` at `75.53 s`).
- **Graphics & shaders:** `3,337` shaders (`3,689` Vulkan 1.3 SPIR-V modules validated; full split `5.34 s`, targeted split `3.52 s`, all 5 TSVs byte-identical); `depth_mode zero` confirmed on device; `340` graphics + `68` compute pipelines (`0` failed), `192` prewarm keys; `0` `[RED]` errors.
- **Memory, audio, saves & thermals:** Footprint `1,138 / 1,896 / 1,958 MiB`, GPU `518 / 1,004 / 1,038 MiB`, thermal `0/0/0`. `0` audio underruns across `164,000` callbacks. `14` atomic save commits succeeded.

## Builds

Version `v1.5.1` (`262144`), Unity `6000.0.62f1` IL2CPP, SDK `20.5.19`, NVN.
