<!-- games table row: sdk=13.3.5 | engine=Unity 2019.4.36f1 (IL2CPP), CRIWARE -->
# Life is Strange: Before the Storm Remastered (`010008501186E000`)

Base game 1.0 (v0), SDK 13.3.5, NVN. Modules `main`, `subsdk0` (NintendoSDK_movie) and `sdk`. Made on the owner's own PC (Linux) from their own dump.

`01007B70145CE000` carries the same name and is a title of its own, not covered here.

## Status

**Playable, with a skin fault (2026-12-31).** Two sessions, 2 hours 14 minutes and 20 minutes, cutscenes included, without a crash. The player estimates about 10 minutes of the second were play outside cutscenes.

- Device: OnePlus CPH2771 (SM8845, Adreno 829, 12 GB, Android 17), Turnip Gen8 V41 (Mesa 27.0.0-devel git-da3f9ea9b1), app 0.2.3.
- Settings: 1x resolution, frame rate cap 30, no frame generation, Background pipelines on, nothing in Extra environment.
- First session, test kit 0.1.1 (240,600 frames): median 30 game frames a second, 25 of 1,604 five-second windows under 28; footprint peak 2,260 MiB; 104 save commits; no `[RED]` line; no failed pipeline.
- Second session, kit 1.0.0 (37,200 frames): median 30 game frames a second, 4 of 248 five-second windows under 28; footprint peak 2,151 MiB; 12 save commits; no `[RED]` line; no failed pipeline.
- Qualcomm's system driver 842.53 ran only briefly, for the skin fault below: about 20 ms of GPU time a frame, against about 6 ms with Turnip.

Test kit 0.1.1 has the same settings and shaders as 1.0.0.

## Known problems

- **Pale patches with thin bright outlines on skin** (faces, necks, hands). A Switch running the same version draws the skin correctly. The same patches appear with Turnip Gen8 V41 and the system driver 842.53, and `TU_DEBUG=sysmem,flushall` and `IR3_SHADER_DEBUG=nopreamble` do not change them. Cause not known.
- **Pauses while a scene loads**: groups of long frames, 0.3 to 7 seconds in all, 16 times in the first session.
- **2x resolution with frame generation** ran out of memory after 21 seconds with test kit 0.1.0. `baseline 3`, in the kit since 0.1.1, frees the replaced render targets of the game's dynamic resolution; 2x was not tried again with it.

## Files

1,345 RomFS files, 12.5 GB: 526 UnityFS bundles under `Data/StreamingAssets/Bundles/`, CRIWARE sound (`.acb`, `.awb`) and 35 Sofdec movies (`.usm`) under `Data/StreamingAssets/Video/PC/`.

## Shaders

57,098 shaders (31,139 vertex, 25,931 pixel, 24 compute, 4 geometry): 57,087 from the Unity files under `Data/`, 11 in `main` (Unity's player).

## Memory

The survey's layout for Unity games with virtual address memory: a 5 GB block (`mem_reserve 0x140000000`, `mem_alias 0x118000000`), the NPDM's 16 MB of system resource and 39-bit address space.
