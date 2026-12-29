# LEGO The Incredibles (0100F19006E04000)

## Status

The Polish opening, first drill fight and all three street rescues ran on Android with the two Vulkan upload fixes. The game moves its 3D color table when leaving the drill. Without the volume mirror the street can turn red and green even when reloading the same street from a checkpoint looks normal.

The profile starts at 30 fps. Display pacing at 60 fps is experimental. In a short street test the game clock advanced 20 seconds during the same 20-second movement and jump sequence at both rates.

## Tested on

AYN Thor, Snapdragon 8 Gen 2, Adreno 740, 12 GB, Android 13. With kit 2.0.0 and both upload fixes on Turnip 27.0.0-R2, the Polish opening and drill fight led to the street with normal colors. Use a new slot and select Polski to repeat this check. Earlier local profile runs covered all three rescues, speech and subtitles.

From a copied street checkpoint, the 60 fps option averaged 55.09 displayed fps over 46 seconds on Turnip. The system driver reached the fight at the default 30 fps. This checkpoint skips the color change.

## Builds

- 1.0.2 (v131072), main `414d247f3fd8084ebecb2de9c6b07f6e`. Full and targeted scans agreed on 14,269 NVN shader keys. The Parr Family Vacation Character Pack mounted during the run.

## Open

The kit requires both Vulkan upload fixes. Two-player play, later missions, selection of the add-on characters and the drill transition on the system driver remain untested.
