<!-- games table row: sdk=18.3.2 | engine=Unreal Engine 5, Wwise -->
# Life is Strange: Double Exposure (`0100B2301F4A8000`)

Update 1.0.3 (v196608) over the base game (v0), SDK 18.3.2, NVN. Modules `main`, `subsdk0` (NintendoSDK_movie) and `sdk`. Made from the owner's own cartridge dump: the survey's provisional profile and a full shader split on a PC (Linux, unoodle worker).

## Status

**Plays: Episode 1 finished, Episode 2 begun, switching between the two timelines works (kit 1.0.1, 2026-12-30).** About two and a half hours over three sessions, cutscenes included, without a crash. Not yet played: the rest of the game.

- Device: OnePlus CPH2771 (SM8845, Adreno 829, 12 GB, Android 17), Turnip Gen8 V41 (Mesa 27.0.0-devel git-da3f9ea9b1), app 0.2.3. Qualcomm's own driver was not run.
- Kit 1.0.1, Resolution scale 1x, docked, Background pipelines off (recommended), frame rate cap 30, frame generation turned off in the first seconds. The logged session (70 minutes, 124,500 frames): median 30.0 game frames a second, 22 of 835 five-second windows under 28; frame time p50 33.32 ms, p95 38.6 ms (medians of the 300-frame windows); GPU busy p50 3.4 ms; footprint 1.8 GiB, peak 2,242 MiB, back to 1,815 MiB at the end; no `[RED]` line; no failed pipeline; no draw skipped.
- Area loads stop the picture for 2 to 5 s. Making pipelines on the frame took up to 1.3 s of the longest (4.9 s) and at most 0.5 s of the others.
- Leaving the app and coming back works, and saves load in a new session.
- Kit 1.0.0 at 2x with frame generation: 41 logged minutes, median 29.9 game frames a second, footprint peak 1,956 MiB.
- The build on the phone took 6 min 8 s; 22,352 of 22,352 shaders.

## Found on this game

- **The first photo from Max's camera was black** (Background pipelines on, the launcher's default). The photo is drawn once into a 1024x768 target and kept. In the logged session the first photo's frame (39,330) skipped one draw while its pipeline was made: vertex `18e4b85d36c115cd`, pixel `d232c91b4aad0cbc`, both of the engine's global library, 15.2 ms in the background. The profile recommends Background pipelines off since kit 1.0.1; not yet run without a pipeline cache.
- **White edges on hair and far objects, flickering: Resolution scale 2x.** Gone at 1x on the same phone (2026-12-30, reported by eye, Upscaler native), where the frame rate was also better. At frame 4 of the 2x log the 1024x576 depth target goes back to 1x (`down (pass mix)`: its pass has a target that cannot be scaled), so passes at 2x probably read depth at 1x. Play at 1x. 1.25x and 1.5x were not tried.
- **Docked and handheld look the same** (compared by eye). Docked, the logged window is 1280x720 and the scene's depth target 1024x576.
- Characters hold their earlier pose for a moment after some camera cuts. Not compared with a Switch.

## Shaders

22,352 shaders (818 compute, 19,490 pixel, 2,044 vertex) from nine IoStore shader libraries (`SF_GLSL_SWITCH_MOBILE`): the engine's global one and Chronos chunks 0 to 7.

## Memory

The survey's Unreal layout with the NPDM's 39-bit address space and 20 MB of system resource; it held in every session.
