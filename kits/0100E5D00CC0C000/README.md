# Unravel Two
<!-- games table row: sdk=6.4.0 | engine=PhyreEngine -->

## Status

Unravel Two 1.0.1 reaches Foreign Shore in single player. I switched Yarnys, carried one through the fence and jumped over the first log. The scene stayed visible, including the lower left, through two round trips between Graphics and Performance on each driver.

Prepare reads the split KIT archives and the compute shaders inside them with [Core v2 #721](https://github.com/davdxpx/peanuts-native/pull/721). The shader map uses KIT member name hashes so the source labels and row order match the reader. [The Chapter 1 fix](https://github.com/igawa6/peanuts-native/pull/3822) preserves a compute write before the game reads the buffer count.

## Tested on

On January 1 I imported the unsigned 2.0.1 kit on an AYN Thor (Adreno 740, 12 GB, Android 13) running Core v2 `b61b8aa049c6`. Prepare found 2,629 shaders, including 398 compute shaders. All 3,975 Vulkan modules from the device passed validation.

Each driver started with an empty pipeline cache and its own save. I sampled the game surface on the beach for 16 seconds in Graphics and 20 seconds in Performance, docked with frame generation off.

| Driver | Graphics, 1920×1080 | Performance, 1280×720 | Peak PSS during samples |
|---|---|---|---|
| Turnip 27.0.0-R2 | 30 fps | 60 fps | 2,186 MiB |
| Qualcomm 512.676.53 | 30 fps | 60 fps | 1,931 MiB |

## Builds

| Game version | System build | main build ID |
|---|---|---|
| 1.0.1 | v65536 | `f04d4fe8bf580369c4a44a810645ece7` |

## Open

Both drivers logged brief audio underruns and a pause of about 1.15 seconds at startup. Local co-op and later chapters are untested. The 256 MiB fallback alias size is an estimate. Android uses the NPDM layout.
