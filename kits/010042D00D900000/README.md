# LEGO Star Wars: The Skywalker Saga

This experimental kit covers the 1.10.0 update (v589824). The [base game work](https://github.com/igawa6/peanuts-native/pull/1609) uses a different build. The full and targeted scans agreed on all five tables, with 97,648 shader keys from DAT archives and 667 from the executable.

## Prepare and rendering

The update needs the [DAT reader](https://github.com/igawa6/peanuts-native/pull/2961) and [executable reader](https://github.com/igawa6/peanuts-native/pull/2962). Background pipeline compilation left much of the opening black on the test build. The profile recommends keeping it off. The game controls pacing at 30 fps.

In Episode IV, two large texture copies exceeded the one-dimensional dispatch limit. The corridor lighting test used a build with [two-dimensional dispatch](https://github.com/igawa6/peanuts-native/pull/3155) enabled directly. The proposed engine change is opt-in. The kit alone cannot enable it. Check the default engine path before release.

## Device results

On AYN Thor with Turnip 27.0.0-R2, an integrated test build reached the Tantive IV corridor, combat, building and the two-character power puzzle. The run used Polish and included the Polish Language Pack and Mumble Mode. A warm run averaged 29.99 fps over 1,818 seconds of samples after excluding three recording gaps. The log still reported texture ID 262403 beyond the table.

The installed kit, a cold start with the final renderer, and other episodes remain untested.

[Shader map discussion](https://github.com/igawa6/peanuts-native/issues/2949)
