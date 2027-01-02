# Sam & Max Save the World (`0100CD301354E000`)

Update `2.2.0` (`v851968`) over base `1.0.0` (`v0`). Custom Telltale Tool engine (Skunkape Games).

## Shaders

21,430 shaders mapped from `SM1_nx_ShadersPatch01.ttarch2` and `SM1_nx_Shaders_mem.ttarch2` (`#TT2@` offsets), plus 43 compute shader facts.

## Status

Playable at 60 fps on default settings (`SGSR 1`, `60 fps`, all Advanced switches on Auto) on both Turnip and the Qualcomm system driver.

## Tested on

- OnePlus Pad 2 (`Adreno 750`, 12 GB RAM, Android 16), `peanuts-native-0.2.3`:
  - **Turnip `26.0.0-R2`** (`Mesa 26.0.0-devel`, Vulkan `1.4.330`), 60 fps: `15.1 min` (`54,204` frames) past the opening scene, locked `60.0 fps`, median `p50 16.72 ms` / `p95 18.52 ms`, max `70.40 ms`, GPU busy `p50/p90 11.3 / 12.2 ms`, `372` graphics + `44` compute pipelines, `0` failed, `0` crashes, save commits working.
  - **Qualcomm system driver** (`1.3.128`, build `f6b5df5188`), 60 fps: `7.9 min` (`28,500` frames) past the opening scene, locked `60.0 fps`, median `p50 16.70 ms` / `p95 17.75 ms`, max `76.73 ms`, peak footprint `900 MiB`, GPU busy `p50/p90 11.7 / 12.6 ms`, `202` graphics + `3` compute pipelines, `0` failed, `0` crashes.
- AYN Thor (`Adreno 740`, Android 13), `peanuts-native-0.2.3`:
  - **Turnip T30 Mr. Purple** (`26.3.0-devel`, Vulkan `1.4.359`), 60 fps: `16.6 min` (`59,700` frames) past the opening scene, `56–60 fps`, median `p50 16.88 ms` / `p95 16.90 ms`, GPU busy `p50/p90 6.1 / 8.1 ms`, `414` graphics + `44` compute pipelines, `0` failed, `0` crashes (includes a `22 s` background pause and two brief audio underrun spikes of `33` and `32`).

## Builds

| Version | Module | Build ID |
|---|---|---|
| `1.0.0` (`v0`) | `main` | `4fbe0b4d08d5393439d64ac494d0f0c9` |
| `2.2.0` (`v851968`) | `main` | `38c26ff16b0a719e3ab55f0ae4b1e4bb` |
| `2.2.0` (`v851968`) | `sdk` | `d9add76fc264863d85fbbd1d70076c76` |
