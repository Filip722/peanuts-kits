# Overcooked! All You Can Eat
<!-- games table row: sdk=10.4.1 | engine=Unity 2019.4 -->

## Status

The desktop packer rewrote the Android code modules for 1.0.12. The full and targeted splits found 520,394 shaders and produced identical map, facts, shader pair and pipeline pair tables.

## Tested on

Linux desktop. The full split took 66.947s and the targeted split took 126.628s. The device results below predate the kit import.

The shader map is 104,058,780 bytes. Its four parts preserve the original row order and line endings. The app must join them at build time. See [the table size report](https://github.com/igawa6/peanuts-native/issues/2637).

On AYN Thor (12 GB, Android 13, Turnip 27.0.0-R2), the earlier profile completed the 329-file scan and map comparison with [smaller scan batches](https://github.com/igawa6/peanuts-native/pull/3599) and [streamed comparison](https://github.com/igawa6/peanuts-native/pull/3587). The run stopped during shader translation. A separate desktop build reached the first kitchen with [the preparation guard](https://github.com/igawa6/peanuts-native/pull/3590). Switching chefs, chopping lettuce and putting it on a plate worked.

## Builds

| Game version | System build | main build ID |
|---|---|---|
| 1.0.12 | v786432 | `5582cbf6d1a747428e93752eaee8d5c3` |

## Open

Finish a clean Android build with the installed kit. In the first kitchen, switch chefs, chop and plate lettuce, serve a dish and advance to the next kitchen. Check co-op and the Swedish Chef add-on separately. The heap and alias sizes are estimates. Check memory use, audio and game speed during sustained play.
