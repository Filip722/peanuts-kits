# WarioWare: Move It!
<!-- games table row: sdk=14.3.0 | engine=Bezel Engine -->

## Status

The desktop packer rewrote the Android code modules for 1.0.0. The full and targeted splits found 27,773 shaders and produced identical map, facts, shader pair and pipeline pair tables.

## Tested on

Linux desktop. The full split took 50.794s and the targeted split took 14.115s. The device results below predate the kit import.

On AYN Thor (12 GB, Android 13, Turnip 27.0.0-R2), the earlier profile stopped at startup with error 0x58cca. [HOME button handling](https://github.com/igawa6/peanuts-native/pull/3583) reached the controller instructions. With a local port of [paired controllers](https://github.com/igawa6/peanuts-native/pull/2249) too, Story reached four microgames.

From a fresh save, choose Story, one player and the right hand. Hold ZL and ZR for Grip, then start Stone-Cold Welcome. Shake worked in Escape. Outrace and the bells failed with both hands receiving the same motion. The log also reported eight unbound textures for shader `d90cdbfe284b0f4d`.

## Builds

| Game version | System build | main build ID |
|---|---|---|
| 1.0.0 | v0 | `79649021424c00fc3168d8f1fea6d829` |

## Open

Repeat the Story route with the installed kit. Check separate motion for each hand, grip changes, the right controller's IR camera and the texture warnings. The heap and alias sizes are estimates. Check memory use, audio and game speed during sustained play.
