# The Expanse: A Telltale Series - Deluxe Edition

- Title ID: `01001DD020796000`
- Build: base game 1.0.0 (v0), SDK 17.5.8, Unreal Engine 4.27 on NVN
- Shaders: 9,930 (907 compute, 23 geometry, 7,724 pixel, 1,276 vertex), in 1,276 pairs, from the `pakchunk` files
- Build IDs, modules, frame rate target and depth mode: [nxnative](https://github.com/seedds/nxnative) (`dm/games/01001DD020796000`, MIT, `profile/NXNATIVE-LICENSE.txt`)
- Memory layout: Zhuk86's profile in [igawa6/peanuts-native#1728](https://github.com/igawa6/peanuts-native/pull/1728)

## Status

Runs on an AYN Thor Max (Adreno 740, Android 13, Peanuts Native 0.2.3, Turnip v27.0.0-R1): two runs of 11 and 26 minutes in Episode 1, past the tutorial, no crash and no fault seen, median 60 fps at the 60 cap with frame generation on (LSFG x2). Progress saved at the end of the tutorial was there after closing the game and starting it again. The game saves rarely: in the second run the first save came after 17 minutes.

igawa6/peanuts-native#1728 reports about 4 hours on a Snapdragon 8 Elite Gen 5 with Turnip T30, into Episode 3. It also reports that Turnip T30 loses the device at a resolution scale above 1x. That was not tried with this kit.

## Open

- A few long frames while the game runs (up to 1.0 s, some of them while it loads)
- The Qualcomm driver, play without frame generation, other frame rate caps, and everything after the first part of Episode 1
- A prewarm seed
