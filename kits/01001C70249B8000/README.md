# The Invincible

Build kit for **The Invincible** (`01001C70249B8000`, base `1.0.0` / `v0`, Unreal Engine 4.27 IoStore, NintendoSDK `22.2.4`).

## Build notes

- Modules: `main`, `subsdk0` (`NintendoSDK_movie`), `sdk`.
- Shaders: `16,256` NVN shaders (`29,667` SPIR-V modules) grouped by `ShaderArchive-Global-=global ShaderArchive-=game`; `shader_files.tsv` targets the IoStore `.ucas` archives directly.
- Profile tuning:
  - `depth_mode zero`: matches UE4's `near=0` depth convention.
  - `pool_giveback async`: moves placed-memory give-backs off the render thread (`1,568` give-backs with `0 ms` placement-lock wait in device testing).

## Device testing

- **Device:** AYN Thor Max (Android 13, Adreno 740, Turnip `A6xx_A7xx_P1-Fix` / Mesa `27.0.0-devel`).
- **Build:** Preliminary `Devnuts` `0.1-bringup` (`3086b5186177`) with unsigned `.pnk` kit (`1.0.0`).
- **Result:** Playable across `32,636` frames (`630.0 s` across `126` `>=15`-draw pace windows; last longframe at `636.16 s`).
  - **FPS / frame time:** `50.5` FPS median (`1.0` min at startup, `60.3` max, `59.8` FPS in final windows); frame time p50 `16.37 / 19.62 / 23.12 ms`, p95 `18.38 / 22.59 / 69.53 ms` (`108` windows reported at 300-frame intervals); GPU busy p50/p90 median `18.9 / 19.4 ms`; `32,332` frames counted on screen (`4,689` dropped).
  - **Worst frames:** `4,814.9 ms` during initial startup (frame `4` at `6.78 s`); worst post-startup frame `932.5 ms` (frame `1506` at `34.43 s`).
  - **Memory / thermal / pipelines:** footprint `1,712 / 2,502 / 2,749 MiB`, GPU memory `439 / 1,727 / 1,976 MiB`, thermal status `0 / 0 / 0`; `296` pipelines compiled (`297` keys saved, `0` failed, `stubs=0`).
  - **Audio:** `0` underruns (`0.0 ms` zero-padded) across `168,000` callbacks (`audio #0`, `84` windows).
  - **Known notes:** `1` non-fatal UE4 `[RED]` for packed depth-stencil buffer-to-texture copy (`format 0x33`); session ended via user stop (`cut_short` in `log_digest`).
