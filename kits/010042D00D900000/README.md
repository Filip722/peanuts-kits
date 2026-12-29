# LEGO Star Wars: The Skywalker Saga

This kit covers **1.10.0** (update v589824, main `ec593a5f9552100a9fe95c4ca9e34873`). The [base game](https://github.com/igawa6/peanuts-native/pull/1609) uses a different build.

## Prepare and rendering

Kit 2.0.1 requires baseline 4 and six app features. The first targeted release is 0.3.0. If the app lists missing requirements, update it before building the game.

If you can read the language names but can't see the flags or the selection, check the Prepare log. On Thor an incomplete build went ahead with only 589 of 98,315 shaders. The menu still took input and the subtitles kept playing over black scenes. Polish worked once I rebuilt the game with both readers.

- Use a build with the [DAT reader](https://github.com/igawa6/peanuts-native/pull/2961) and the [executable reader](https://github.com/igawa6/peanuts-native/pull/2962). Rebuild this game once if the old pack is incomplete. Keep the save. The split should find 97,648 shaders in the archives and 667 in the executable. The full and targeted scans agreed on all five tables.
- Keep the recommended **Background pipelines** setting off. Compiling in the background missed draws in the opening on an earlier build.
- The [source buffer fix](https://github.com/igawa6/peanuts-native/pull/2980) keeps a texture upload when it spans more than one buffer. An earlier build dropped five such uploads. With the fix I saw a 4 MiB upload cross a boundary during the opening.
- The [large texture copy fix](https://github.com/igawa6/peanuts-native/pull/3155) at baseline 4 lets Thor dispatch two rows of 32,768 groups. With it disabled the driver limit of 65,535 per row meant skipping those copies. An earlier build showed rainbow lighting in the first Episode IV corridor.
- The [3D texture fix](https://github.com/igawa6/peanuts-native/pull/2982) keeps all slices of the lighting textures. I also used [uploads after pending copies](https://github.com/igawa6/peanuts-native/pull/4017). Without that change the first draw after a move could briefly use the old contents of a temporary buffer.

## Frame rate

The game defaults to **30 fps**. Long-press the cover, open **Graphics → Frame rate cap** and choose **60 fps** to try the higher rate. Frame generation was off. The kit uses display pacing and the host's limiter. It makes no changes to game code.

I loaded two copies of the same Polish Episode IV save. The same three seconds of forward input ended with 26 on the objective marker in both runs. I also matched the scrolling text over ten seconds between shots. Ten seconds at 30 fps took approximately ten seconds at 60 fps, within a tenth of a second. I didn't check every cutscene or later episode for timing.

## Status

On Turnip the flags and selection outline appeared, the outline moved to Polski, and the opening played through to the title. Both caps got through the first firefight on the Tantive IV. At 60 fps I also played past Vader's entrance, opened the next door, fought the next group and switched between Leia and Captain Antilles at the power puzzle.

| Cap | Sample | Displayed fps | Median interval | Slowest interval | Peak sampled PSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| 30 | 123 s | 29.92 | 33.32 ms | 133.30 ms | 4,012 MiB |
| 60 | 738 s | 59.10 | 16.67 ms | 200.03 ms | 3,864 MiB |

I took these measurements on kit 1.1.0. I sampled the game surface from the first movement, including the intervening short cutscenes and stalls. These are warm-cache presentation intervals. The 60 fps run included at least ten minutes under player control. The longest interval was in the Vader sequence.

I repeated the 60 fps run on kit 2.0.0 with the upload fix. I played past the firefights and used Leia and Captain Antilles to cross the electrified corridor. Over 764 seconds from the first movement I measured 59.09 fps, a 16.67 ms median, 33.33 ms at the 99th percentile and a 199.99 ms stall during Vader's entrance. Peak sampled PSS was 3,975 MiB. This included at least ten minutes under player control. The ten-second crawl comparison came out within 0.02 seconds.

## Tested on

AYN Thor, Snapdragon 8 Gen 2, Adreno 740, 12 GB, Android 13. I imported kit 1.1.0 from a file, rebuilt on the phone and used Turnip 27.0.0-R2. The test app was a local 0.2.3-skyfix-dev build on `15348bac7` with the two readers, [source gathering](https://github.com/igawa6/peanuts-native/pull/2980), [3D texture uploads](https://github.com/igawa6/peanuts-native/pull/2982) and the large texture fix. The game had the Polish Language Pack and Mumble Mode installed.

On Qualcomm 0x802a4035, the Polish opening reached the title lineup on kits 1.0.0, 1.1.0 and 2.0.0. I observed a long pause just before the title on 2.0.0. I only checked the opening on those versions.

On Qualcomm 0x802a4035 with 2.0.1 I got through the Polish intro and moved Leia around the first corridor in Episode IV. With the cap set to 60 fps, the game surface averaged 35.11 fps over 35 seconds there. I saw longer pauses near the title, including one frame that took about three seconds.

I imported 2.0.0 from a file and rebuilt on Thor with the additional upload fix. The only change inside the kit is the compatibility manifest. The full build took 10 minutes 28 seconds. It found all 98,315 shaders. With an empty pipeline cache on Turnip, I moved the cursor to Polski and watched the intro to the title.

I imported 2.0.1 on a local build of `3086b5186` with all six features. Prepare reused 97,314 shaders and checked 1,001 against fresh translations. All matched. On Turnip I loaded a copy of the Polish Episode IV save, practiced aiming and fought the stormtroopers as Leia. At the 60 fps setting the game surface averaged 57.88 fps over 120 seconds, with a 16.67 ms median and a longest interval of 183.35 ms.

## Open

- On one 2.0.1 run the renderer bound 747,520 bytes of a 1 MiB storage buffer. I didn't see a visual problem I could tie to it.
- A texture ID warning (262402 or 262403) still appears. Neither cap logged a missing shader or a skipped 65,536-group copy.
- The upload fix removed flashes on moved lighting textures. I still saw one bright frame at a scene cut in some runs.
- I have not checked other episodes, multiplayer, other devices or a released app.

[Shader map discussion](https://github.com/igawa6/peanuts-native/issues/2949)
