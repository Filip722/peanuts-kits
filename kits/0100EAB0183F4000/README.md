# Harvest Moon: The Winds of Anthos

This experimental kit covers 1.4.3 (v458752) on Android. The full map has 134,982 shader entries. The targeted scan reproduced the map, facts, shader pairs and pipeline pairs byte for byte.

## Prepare

The original build stopped at `main+0x443b18` while rewriting a Unity IL2CPP method call. The Thor run used a local rewriter change. The [shared rewriter PR](https://github.com/igawa6/peanuts-native/pull/2495) handles a similar call in Moving Out 2. Verify this build against it before release.

## Device results

On AYN Thor with Turnip 27.0.0-R2, the player reached Lectenbury Village, tilled, planted and watered all nine plots, then explored the fields during the chicken quest. Six active sections totalled 613.7 seconds at the game's 60 fps setting. Peak PSS was 3,623 MiB. The alias mapping reached 7.26 GiB of the 7.375 GiB reserved for it. Larger areas may need more room.

The system driver reached the tilling tutorial. Both runs used the local profile. Check Prepare from the installed kit, saving and reloading, and later areas before release.

[Shader map discussion](https://github.com/igawa6/peanuts-native/issues/1754)
