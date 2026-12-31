# Unravel Two
<!-- games table row: sdk=6.4.0 | engine=PhyreEngine -->

## Status

Unravel Two 1.0.1 reaches Foreign Shore in single player. Earlier tests covered Continue and the cave past the lighthouse. The kit 2.0.1 checks below used new slots.

Prepare needs the split KIT and Phyre compute readers in [Core v2 #721](https://github.com/davdxpx/peanuts-native/pull/721) or [Native #3525](https://github.com/igawa6/peanuts-native/pull/3525) and [#2561](https://github.com/igawa6/peanuts-native/pull/2561). The Chapter 1 crash fix landed in [#3822](https://github.com/igawa6/peanuts-native/pull/3822). It preserves a compute write before the game reads the buffer count.

The 2.0.0 kit had the right 2,629 shader keys, but its source labels used offsets in the numbered files. Android rejected the different row order from #721. Kit 2.0.1 uses KIT member name hashes so the readers agree on every row.

## Tested on

On an AYN Thor (Snapdragon 8 Gen 2, 12 GB, Android 13) I imported the unsigned 2.0.1 kit into a local build of #721 at `6d1fdbd55`. Android Prepare found all 2,629 shaders with the Rust reader. All 3,975 Vulkan modules in the resulting library passed validation on the host.

I switched Yarnys, carried one through the fence and jumped over the first log. Switching from Graphics to Performance and back twice on each driver kept the lower left of the scene visible. These are brief game surface samples on the beach, docked with frame generation off.

| Adreno 740 driver | Graphics, 1920×1080 | Performance, 1280×720 | Peak sampled game PSS |
|---|---|---|---|
| Turnip 27.0.0-R2 | 30 fps over 16 s | 60 fps over 20 s | 2.17 GiB |
| Qualcomm 512.676.53 | 30 fps over 16 s | 60 fps over 19 s | 1.91 GiB |

## Builds

| Game version | System build | main build ID |
|---|---|---|
| 1.0.1 | v65536 | `f04d4fe8bf580369c4a44a810645ece7` |

## Open

Both runs logged brief audio underruns. The system driver run also logged one dropped AAC frame during a movie. Local co-op and later chapters are untested. The 256 MiB fallback alias size is an estimate. Android uses the NPDM layout.
