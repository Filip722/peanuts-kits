# GOD EATER 3 (`01001C700873E000`)

Base version 2.5.1 (`v0`, NCM v720896), BANDAI NAMCO Entertainment, Nintendo SDK 6.4.2, NVN and CRIWARE. The host loads `main`, `subsdk0` (NintendoSDK_movie) and `sdk`. Engine not separately verified.

Profile made from a survey of the user's own `.nup`, read in place (no unpacking/extraction); **bring-up is still open** — no Mac, iPhone or Android run has been made.

## Identity

- Title ID / program ID `01001C700873E000` (NACP and NPDM `ACI0`), one `base` package, no updates or add-ons.
- NACP title `GOD EATER™ 3`, version `2.5.1`, publisher `BANDAI NAMCO Entertainment Inc.`.
- `main` 21.7 MB + 96.3 MB bss, `subsdk0` 3.6 MB, `sdk` 5.2 MB, `rtld` 7.4 KB; `nvnBootstrapLoader` in `main` and `sdk` (NVN); CRIWARE strings in `main`.
- `build v0 2.5.1` keyed by NSO build ID: `main=c0f144f5139f542ef1aedc8cdfe34251`, `subsdk0=16577266bb9797abf6029f85025f6d35`, `sdk=184751379007f9c50fc96ba4d26a5dca`.

## Memory

- NPDM declares **0 MB of system resource** (`sys_resource 0x0`, `IsVirtualAddressMemoryEnabled` false).
- `main` sets its own heap of at most pool − 64 MB − 96 MB of bss (96 MB `main` bss counted as used). The rewritten modules take `0x5dac000` (93.7 MiB), so the default 64 MiB made it ask for a heap of `0xc3400000`, more than the pool has beside them, and it stopped in `nninitStartup` on three phones ([#468](https://github.com/davdxpx/peanuts-kits/issues/468), [#431](https://github.com/davdxpx/peanuts-kits/issues/431), [#521](https://github.com/davdxpx/peanuts-kits/issues/521)). `mem_used 0x6000000` is from that sum. With it the game starts and plays at 30 fps on an Adreno 710 ([#560](https://github.com/davdxpx/peanuts-kits/issues/560)).
- Initial keys from `dm/games/profile_guess.py` (provisional, refine on a real boot): `mem_reserve 0x100000000`, `mem_alias 0x10000000`, `mem_stack 0x10000000`, `app_pool 0xCD500000`, `sys_resource 0x0`.

## Files and shaders

- RomFS: 43 files, 15.17 GB; `romfs_marker resource/common/boot_config.ini`.
- `resource/target/nx/pack/mount/retail/archive*.pk` / `.pkh` / `.pfs` (CRI packs, `archive_patch10` overlay), CRI USM `.usm` videos under `resource/target/nx/video`, `config.ini` / `boot_config.ini`.
- NVN shaders are embedded in `main` as BNSH: `dm/gfx/tools/shader_split.py` read the `.nup` in place (no extraction) and found **4,735 shaders** (194 vertex, 4,537 pixel, 4 compute; 164 variation pairs; 4 compute answers in `shader_facts.tsv`), `shader_map.tsv` packages `vs_main.bin` / `ps_main.bin` / `cs_main.bin`, no PC shader pairing. `shader_groups` left empty (all sources are `main`).
- `pso_pairs.tsv` empty; `pso_manifest.tsv`, Android shader library and PSO prewarm not built yet.

## Found on this game

- **Characters and places are black on app 0.2.3** ([#560](https://github.com/davdxpx/peanuts-kits/issues/560)): `shader_map.tsv` has 5,547 shaders, and 812 of them are in the `.pk` archives of the RomFS. App 0.2.3 has no reader for those archives, so a phone builds only the 4,735 of `main` (`runtime shaders: 812 missing from the pack`), and up to 84 % of the draws are skipped. A reader is proposed in [igawa6/peanuts-native#1589](https://github.com/igawa6/peanuts-native/pull/1589).
