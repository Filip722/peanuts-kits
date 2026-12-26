# It Takes Two (`010092A0172E4000`)
<!-- games table row: sdk=13.3.5 | engine=Unreal Engine 4 (NVN RHI) -->

This kit supports the base game with update 1.0.2 (v131072) or 1.0.5 (v327680).
It Takes Two uses Unreal Engine 4 with Nintendo's NVN RHI. Its modules are `main`, `subsdk0`
(NintendoSDK movie library) and `sdk`. The 10 GB Unreal pak in the RomFS,
`Nuts/Content/Paks/Nuts-Switch.pak`, stores the material shaders inline in the cooked
packages (Oodle) alongside `Engine/GlobalShaderCache-GLSL_SWITCH.bin`.

## Status

On 1.0.5 with the Full Game add-on, both local players reached the shed on Turnip.
The test used the combined profile before packaging. The system driver crashed on Thor.

On 1.0.2 the game boots from the library with sound and player control. The default cap is
60 fps; 90 and 120 are offered, and 120 was measured (below): the frame time p50 is 8.33 ms where
the phone keeps up, and the run averaged 87.7 fps over 816 s. The profile started as the working
[nx2android port](https://github.com/GJR787878/nx2android-it-takes-two), whose runs are kept below
as the history of the same device.

## Tested on

### Android: OPPO OPD2409, Turnip "Gen8 V39-patched"

Adreno 830v1 (Snapdragon 8 Elite), 15.1 GiB RAM, Android 17 (SDK 37), 144 Hz panel; driver Turnip
Gen8 V39-patched, Mesa 27.0.0-devel (git-2648b2059f), Vulkan 1.4.367 (the Qualcomm system driver
did not run). Build `main=c4067e8cb3258656d8e9b448ee31aa38`, app 1.3.16.

| Run | Cap | Windows | p50 | p95 | GPU p50 | fps median |
|---|---|---|---|---|---|---|
| 2026-12-16, one run, caps switched from the panel | 30 | 26 | 33.33 ms | 36.81 ms | 12.59 ms | 29.9 |
| same run | 60 | 15 | 16.67 ms | 18.28 ms | 8.10 ms | 59.7 |
| same run | 90 | 26 | 11.11 ms | 12.21 ms | 7.67 ms | 89.3 |
| same run | 120 | 40 | 8.34 ms | 10.22 ms | 6.63 ms | 115.8 |

One 518 s run, 107 five-second windows, the cap changed live from the panel between them (the log's
`main: frame limit N fps` lines mark each). Every cap held its own frame time (1/30, 1/60, 1/90 and
about 1/120 s), with no `held at 30 while the device is hot` line and thermal status 0 throughout, so no
window had to be dropped. Frame generation was off (`DM_LSFG=0`); instant replay was on and cost 0.5-1.2
ms a frame in this run. The 120 cap's 22 % dropped frames (median 67 of 300) are frames that arrived late
for the 8.3 ms window, not a lower cap. The player watched the game's own speed through the switches
at 120, 90, 60 and 30: nothing runs fast or slow, so a cap changes how often the frame is presented,
not the game's clock.

The whole run before it, 816 s at one cap:

| Run | Cap | Length | Frames | p50 | GPU p50 | Average |
|---|---|---|---|---|---|---|
| 2026-12-16, gameplay | 120 | 816 s | ~70,500 | 8.33-8.40 ms | 5.1-6.3 ms | 87.7 fps, 13.9 W |

Prepare on the phone: 7 min 27 s for 32,118 shaders (1,652 of 236,434 pak members read, the split
targeted by the profile's `shader_map.tsv`, its tables `the profile's, byte for byte` in the split log),
`runtime shaders: 0 missing from the pack`.

Memory: footprint 1,759-1,904 MiB in the 120 run. 353 stutters, mostly in the shader-learning stretch
and the last ~50 windows of the 120 run, after thermal status 1 (SoC peak 105 °C, GPU 5.5 -> 10.9-13.1 ms).

The nx2android runs this profile was derived from:

| Run | Cap | Length | Frames | p50 | GPU p50 |
|---|---|---|---|---|---|
| alpha11 | 30 | 467 s | 14,100 | 33.14 ms | 12.71 ms |
| alpha12 | 60 | 373 s | 20,399 | 16.65 ms | 8-12 ms |
| alpha13 | 60 | 417 s | ~21,200 | 16.6-16.7 ms | 10.2-11.1 ms |

Memory in the alpha13 run: texture peak 701 MB, final 542 MB, GPU pool 227-382 MB, alias region
mapped 3.00 GB (application pool 3.21 GB). 55 alias stale reads remain.

### Update 1.0.5 on AYN Thor

On the [combined profile](https://github.com/GJR787878/peanuts-native/pull/1), Turnip 27.0.0-R2
on Adreno 740 (Android 13) loaded 32,102 shaders. A camera pan in split screen averaged 59.7 fps
over 421 intervals at 1x, 60 Hz and 60 fps with frame generation off. Both characters moved
independently. The 90 and 120 caps are still experimental on this build.

After first-time setup, choose Play Local and join with a second controller. With scripted input,
send `p2 on`, then `p2 A~0.35`. Press A to start. At character select use `Left`, `p2 Right`, `A`
and `p2 A`, then check each player separately once the game hands over control.

## Builds

| Version | Modules |
|---|---|
| 1.0.2 / v131072 | `main=c4067e8cb3258656d8e9b448ee31aa38` `subsdk0=d0f13015e5badf2243d60a2bc9b978dd` `sdk=3644a6760469451cabc99f00c540acc2` |
| 1.0.5 / v327680 | `main=c33bba0dd553dc5ccce667f61d9856c0` `subsdk0=d0f13015e5badf2243d60a2bc9b978dd` `sdk=3644a6760469451cabc99f00c540acc2` |

The updates share 32,079 shaders. The map tags 39 more for 1.0.2 and 23 for 1.0.5.
One shared vertex shader first appears in an engine material in 1.0.2 and a game material in
1.0.5. Grouping inline materials together keeps that shader in the same package on both builds.

The [1.0.2 test](https://github.com/igawa6/peanuts-native/pull/3310#issuecomment-7871987432)
used [the version-aware reader](https://github.com/igawa6/peanuts-native/pull/3512)
to select all 1,652 archive members and prepare 32,118 shaders. Without it, the targeted scan
misses two members and can fall back to a full scan. For 1.0.5, scanning 1,650 of 236,361
members produced the same tables and shader packages as the full scan.

## What it needs

| Setting | Where | Why |
|---|---|---|
| `shader_groups GlobalShaderCache=global .uexp=game` | `game.tsv` | the engine's global cache plus the material shaders inline in the cooked packages |
| `mem_reserve 0x1030000000`, `mem_alias 0x1008000000`, `mem_stack 0x10000000`, `app_pool 0xCD500000` | `game.tsv` | Unreal's `nninitStartup` reserves a 62 GB region and `FMallocBinned3` takes 37 GB of it; the pool is the 4 GB Switch's 3285 MiB |
| `sys_resource 0x5000000` | `game.tsv` | the NPDM declares 80 MB of system resource |
| NPDM address space type 3 (39-bit) | note only | the NPDM says type 3 (`main.npdm`, META +0xc = 0x37, bits 1-3 = 3); the profile leaves the optional `address_space` row unset because `mem_alias 0x1008000000` and `mem_reserve 0x1030000000` give the same sizes with or without it (`guest_layout.h`) |
| `fps_target 60`, `present_interval display`, `fps_limit 60`, `fps_modes 30,60,90,120`, `fps_limit_max 120` | `game.tsv` | the Switch build is capped at 30; Unreal's own limit is found by name (`t.MaxFPS`), and display pacing with the limiter is how the 90 and 120 caps hold (measured above) |
| `fpslocker c4067e8c… target_f32 0xacf9130/0x0 2 0` | `game.tsv` | the host's own Unreal rows take 15 to 60 only, so 90 and 120 are written into `t.MaxFPS`'s value (the console variable at `0xacf9120`, its value pointer at +0x10, both thread copies) |
| `fpslocker c33bba0d… target_f32 0xbaad130/0x0 2 0` | `game.tsv` | The 1.0.5 build keeps the frame limit pointer at a different offset. |
| `decode oodle` | `extra/pc_build.tsv` | The desktop builder needs the decoder for the inline shaders. |

## Open

- **Qualcomm system driver.** In two 1.0.5 runs on Thor with driver `0x802a4035`, the menu
  lost colours or the game crashed in the driver before the players could start co-op.
- **sRGB present path.** In the nx2android source the sRGB fallback never ran for a normal game
  frame (`im_meta_srgb` stays 0 because the frame goes through `present_one()`), so the picture can
  be lighter than it should be. Whether Peanuts' Android present path needs the same fix is unmeasured.
- **`mem_used`.** Left at 64 MB. If `nnMain` returns at once, the three modules are larger than the
  default and this key has to be set (the Hyrule Warriors: Age of Calamity case in `games/README.md`).

- **The dropped frames at 120** (median 67 of 300) are counted, not explained: whether they are the
  replay worker's 10-20 ms frames or the engine's own 8.3 ms misses is not traced for this title.
