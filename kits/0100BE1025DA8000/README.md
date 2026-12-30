# Opus Magnum: Complete Edition (`0100BE1025DA8000`)
<!-- games table row: build=1.4.1 | sdk=20.5.19 | engine=Unity 6000.0.58f2 IL2CPP | graphics=NVN -->

Update 1.4.1 (`v327680`), SDK 20.5.19, **Unity 6000.0.58f2** (IL2CPP), rendering with **NVN**. Modules `main`, `subsdk0` (NintendoSDK_movie) and `sdk`. The update carries the whole RomFS.

## Status

Kit 1.0.0 runs on an AYN Thor (Adreno 740, Android 13, Peanuts Native 0.2.3, Turnip v27.0.0-R1): about 15 minutes of play, the tutorial only, in a run of 16 min 41 s. No crash and no fault seen in picture or sound; median frame time 16.7 ms at 60 fps. The save was there after closing the game and starting it again.

## Builds

| Module | Build ID |
|---|---|
| `main` | `4ef9686a561e6c3f3ced78d0f9260a20` |
| `subsdk0` | `b1b31ebc17b9417164a4f5fea049367e` |
| `sdk` | `8bfebccd6f5c1392597b364b9ab22a8d` |

`subsdk0` and `sdk` are the builds of BALL x PIT ([010086A022444000](../010086A022444000/README.md)). The converter of Peanuts Native 0.2.3 (`packer/patch_nso.py`, `v0.2.3-1`) rewrites all three modules without an error.

## Memory

The memory keys are [nxnative's](https://github.com/seedds/nxnative/tree/main/dm/games/0100BE1025DA8000) (MIT). The NPDM declares 16 MB of system resource and a 39-bit address space (`main.npdm` META +0xc = 0x37, type 3): `address_space 39`, the Switch's 64 GB alias region, is added here. There is no `stdalloc_cap`.

On the Thor the high-water mark of the alias region was still rising when the run ended: +1.51 GB after 10 s, +2.03 after 447 s, +2.50 after 760 s, +3.00 after 987 s, with 1.22 to 1.27 GB mapped all along. The run made no `SetHeapSize` call, so `mem_used` is not set. Memory peak: 1,669 MiB.

## Frame rate

The game's own pacing is kept: no `present_interval` and no `fps_limit`.

## Shaders

`shader_split.py` (0.2.3) on the update: 6,843 (compute 68, geometry 1, pixel 3,389, vertex 3,385); 6,832 under `Data`, 11 in `main`.

## Movies

17 short H.264 movies without sound in `Data/sharedassets0.resource`, 350x276 (High level 1.3 and Main level 4.0). The Thor decoded the 2 that came up, one of each profile.

## Open

- Everything after the tutorial, and the other 15 movies
- The alias region's high-water mark in a long session
- The online leaderboards, the Qualcomm driver and other frame rate caps
