# LEGO Star Wars: The Skywalker Saga

This kit covers **1.10.0** (update v589824, main `ec593a5f9552100a9fe95c4ca9e34873`). The [base game](https://github.com/igawa6/peanuts-native/pull/1609) uses a different build.

## Prepare and rendering

If you can read the language names but can't see the flags or the selection, check the Prepare log. On Thor an incomplete build went ahead with only 589 of 98,315 shaders. The menu still took input and the subtitles kept playing over black scenes. Polish worked once I rebuilt the game with both readers.

- Use a build with the [DAT reader](https://github.com/igawa6/peanuts-native/pull/2961) and the [executable reader](https://github.com/igawa6/peanuts-native/pull/2962). Rebuild this game once if the old pack is incomplete. Keep the save. The split should find 97,648 shaders in the archives and 667 in the executable. The full and targeted scans agreed on all five tables.
- Keep the recommended **Background pipelines** setting off. Compiling in the background missed draws in the opening on an earlier build.
- The [large texture copy fix](https://github.com/igawa6/peanuts-native/pull/3155) at baseline 4 lets Thor dispatch two rows of 32,768 groups. With it disabled the driver limit of 65,535 per row meant skipping those copies. An earlier build showed rainbow lighting in the first Episode IV corridor.

## Frame rate

The game defaults to **30 fps**. Long-press the cover, open **Graphics → Frame rate cap** and choose **60 fps** to try the higher rate. Frame generation was off. The kit uses display pacing and the host's limiter. It makes no changes to game code.

I loaded two copies of the same Polish Episode IV save. The same three seconds of forward input ended with 26 on the objective marker in both runs. I also matched the scrolling text over ten seconds between shots. Ten seconds at 30 fps took approximately ten seconds at 60 fps, within a tenth of a second. I didn't check every cutscene or later episode for timing.

## Status

On Turnip the flags and selection outline appeared, the outline moved to Polski, and the opening played through to the title. Both caps got through the first firefight on the Tantive IV. At 60 fps I also played past Vader's entrance, opened the next door, fought the next group and switched between Leia and Captain Antilles at the power puzzle.

| Cap | Sample | Displayed fps | Median interval | Slowest interval | Peak sampled PSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| 30 | 123 s | 29.92 | 33.32 ms | 133.30 ms | 4,012 MiB |
| 60 | 738 s | 59.10 | 16.67 ms | 200.03 ms | 3,864 MiB |

I sampled the game surface from the first movement, including the intervening short cutscenes and stalls. These are warm-cache presentation intervals. The 60 fps run included at least ten minutes under player control. The longest interval was in the Vader sequence.

## Tested on

AYN Thor, Snapdragon 8 Gen 2, Adreno 740, 12 GB, Android 13. I imported kit 1.1.0 from a file, rebuilt on the phone and used Turnip 27.0.0-R2. The test app was a local 0.2.3-skyfix-dev build on `15348bac7` with the two readers, [source gathering](https://github.com/igawa6/peanuts-native/pull/2980), [3D texture uploads](https://github.com/igawa6/peanuts-native/pull/2982) and the large texture fix. The game had the Polish Language Pack and Mumble Mode installed.

I also tried kit 1.0.0 with the same app on Qualcomm 0x802a4035. The Polish opening reached the title lineup. I didn't test gameplay or 60 fps on that driver.

## Open

- A texture ID warning (262402 or 262403) still appears. Neither cap logged a missing shader or a skipped 65,536-group copy.
- I saw a few brief bright flashes in the intro. This is separate from the missing shaders that left the scene black.
- I have not checked other episodes, multiplayer, other devices or a released app.

[Shader map discussion](https://github.com/igawa6/peanuts-native/issues/2949)
