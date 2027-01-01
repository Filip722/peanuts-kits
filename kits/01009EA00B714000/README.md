# Horizon Chase Turbo (01009EA00B714000)

## Status

Update 2.6.1 (v1572864) plays on an AYN Odin 2 Pro. The initial local kit 1.1.0 was played for at least 10 minutes on 2026-12-29: the first career race and the first race in Summer Vibes, Rookie Series and Senna Forever were completed. The player reported no visible graphics or audio faults or perceptible slowdowns.

The candidate 1.1.1 was built in the official app and tested by hand with a fresh pipeline cache on each driver on 2026-12-30. The player reported 10 minutes of racing on each driver, no audio or perceived performance issues, and a graphical issue in menus on the Qualcomm system driver. The racing was playable on both drivers. All three add-ons were recognized by the host. Both sessions ended at the player's request, with zero [RED] lines and zero reported audio underruns.

| Measurement (session-wide) | Turnip T31v2 | Qualcomm system |
| --- | ---: | ---: |
| Session duration | 646 s | 681 s |
| Average fps | 59.72 | 59.71 |
| 1% low fps | 48.19 | 51.28 |
| Stutters reported | 23 | 31 |
| Median of window p50 frame time | 16.66 ms | 16.67 ms |
| Median of window p95 frame time | 18.81 ms | 18.18 ms |
| Slowest logged frame | 2861.30 ms | 24650.16 ms |
| Peak sampled PSS | 2222 MiB | 2059 MiB |
| Peak sampled RSS | 2333 MiB | 2171 MiB |
| Average power | 4.28 W | 3.19 W |
| Peak SoC temperature | 57 C | 50 C |
| Pipeline keys collected | 125 | 180 |
| Audio underruns logged | 0 | 0 |

The Turnip maximum occurs around the controller support applet opening and cancellation; the Qualcomm maximum coincides with the game being in the background for 24.6 s, as explicitly recorded in the lifecycle log. These maxima are not race-only frame times. The p50 and p95 values are medians of 126 and 130 windows respectively, not a percentile over all individual frames. Memory was sampled every approximately 10 s (63 and 66 samples). The reported power and temperature are session measurements, which may differ by track, menu time and device conditions.

## Tested on

- AYN Odin 2 Pro, Snapdragon 8 Gen 2, Adreno 740, 12 GB installed RAM (11.0 GiB reported), Android 13.
- Peanuts Native 0.2.3; local PNK 1.1.1, built on the device and tested on 2026-12-30.
- Turnip T31v2: PurpleVK 27.0.0-devel git-4679de8e41, Vulkan 1.4.368, driver ID 18.
- Qualcomm system: Adreno Vulkan 512.676.0 (reported by the app as Qualcomm 676.0), driver build 1a285a84ae, Vulkan 1.3.128, driver ID 8.
- Game-owned frame rate on both drivers, native upscaler and background pipelines enabled. Fresh pipeline cache confirmed at launch for both runs. The Turnip recommendation in 1.1.1 was active.

## Builds

- Update 2.6.1 (v1572864), main build ID 5c4c3e5cba223041868d4a831b9920e2, sdk d9add76fc264863d85fbbd1d70076c76, subsdk0 84e50460493a12f26100e5150fbff271.
- Unity 2018.4.27f1 IL2CPP, SDK 10.4.1, FMOD, NVN, 64-bit ARM, 39-bit NPDM address space and 16 MiB system resource. Heap and pool values are provisional carryovers from 2.1.

The profile originated in [Peanuts Native PR #1300](https://github.com/igawa6/peanuts-native/pull/1300) by arlomonroe for 2.1. It was adapted for 2.6.1 and tested by Panzarin. The main build differs from 2.1, while sdk and subsdk0 are unchanged.

A full split including all three add-ons generated 1,684 distinct shader keys (898 vertex, 771 pixel, 15 compute), the same set as 2.1. Five shader source locations in main changed. The shader facts and pair tables match the previous profile. On the local PC, the full split took 9.14 s and targeted split 4.75 s. The map, facts and both pair tables matched the full split and the kit byte for byte.

| Add-on | Title ID | Version |
| --- | --- | --- |
| Summer Vibes | 01009EA00B7152BD | 0 |
| Rookie Series | 01009EA00B7152BE | 0 |
| Senna Forever | 01009EA00B7152BF | 0 |

## Open

- The Qualcomm system driver shows brief flickering and incorrect-looking transparency layers in menus, according to the player. Video frames at 35.00 and 38.00 s show bright speckles, blocky edges and partial transparency in the blue checkered overlay while transitioning between the menu and title. The exact rendering cause is unverified; the player reports the issue is confined to menus. The 2.1 reference reported a gray gantry sign on Turnip; the player did not report a racing artifact in these 2.6.1 sessions, so the exact gantry comparison remains open.
- Race-only frame-time segmentation and direct Turnip game-clock measurement remain pending. A Qualcomm video shows the race clock advancing from 0.73 s at 74.016 s to 10.73 s at 84.000 s (approximately 10 seconds of game time in 9.98 seconds of video).
- The recorded Android smoke route starts with a World Tour save at 2% progress. The route parser accepts it; replay requires a matching locally supplied seed and has not been run. The video and full log accompany the PR so maintainers can reproduce or adapt it to a fresh save.
- Longer campaign progression beyond the tested races has not been measured.
