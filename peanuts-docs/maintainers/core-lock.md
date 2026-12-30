# Moving the core

`core.lock` names what every kit is checked against:

- `[peanuts_native]`: the app commit whose game profiles were imported, and whose rules the kits follow;
- `[pnk_crates]`: the `.pnk` reader of that app, or a later one that still reads every kit (below). `tools/kitctl/Cargo.toml` pins the same
  commit; kitctl refuses to run when they differ;
- `[abi]`: what every `kit.toml` names in `[abi]`. Kit rules refuses a kit that names anything else. `min_app` is the first app that reads
  kits, and stays: a kit that needs a later feature says so itself (`needs`, [catalog/features.tsv](../../catalog/features.tsv)).

The **Core watch** workflow keeps one issue open while the app has moved: game profiles that changed there (while profiles are still in the
app's `games/`), or a new pnk-crates pin of the app.

## A move

One pull request (label `tooling`, every kit checked by Kit rules):

1. A new pnk-crates pin: the commit in `core.lock` and the four `rev =` of `tools/kitctl/Cargo.toml`, then `cargo update -p pnk` in
   `tools/kitctl` (Cargo.lock).
2. Game profiles changed in the app: `kitctl import <app checkout> --only <title ID>` for each (the app's large tables first: in its
   checkout, `python3 scripts/tables.py get`), `kitctl verify-import` with the same IDs, a `NOTES.tsv` row and version for each kit that
   changed, and `core.lock`'s commit.
3. A new ABI (`core_api`, `profile_schema`, `shader_chain`): `core.lock`'s `[abi]` and every `kit.toml`'s `[abi]`, a new
   version of every kit (their files changed), and a release once the app that reads it is out.

4. A new feature of the app that kits can need: a row in `catalog/features.tsv` with the name from the app's `FEATURES` and the release it
   comes with. No kit changes for it but the ones that use it.

Then `kitctl check` must say every kit is good.

## App gates for 0.3.0+

`[abi].needs` (`catalog/features.tsv`) prevents an older app from installing a kit whose runtime requirement it lacks. It is separate from
Android playtesting (`tests.toml`), which decides whether a kit is `Verified`, `Supported`, `Experimental`, `Broken`, or `Untested`.
For the full architecture (including 32-bit ARM, hybrid updates, collections, and the app UI contract), see
[Feature gates and architecture gating](../development/feature-gates.md).

Feature names in [catalog/features.tsv](../../catalog/features.tsv) follow `<area>.<feature>` (for example `kit.*`, `nvn2.*`, `hid.*`, `friends.*`, `rewriter.*`, `movies.*`, `arch.*`). Base `0.2.3` features must not be listed in `[abi].needs`, and kits with `engine_baseline >= 4` must declare `min_app = "0.3.0"` (since `0.2.3` supports up to epoch `3`).

`core.lock` is on `pnk-crates` `fce5f887c1ff`, ahead of app `0.2.3` (`093ee326a887`), so that kits of 32-bit games can be written and checked (`arch`). Since `a3011d8` (`pnk-crates#10`) the converter also writes `[[driver_rules.actions]]` into `runtime.toml` for each `recommend` row. The app does the same with both forms, so `kitctl check` takes the older one as well: a kit that has it stays as it is and gets the newer one with its next version. A new `runtime.toml` alone would have every player build the game again.

`fs_nan_zero` and `mesh_occlusion` convert now as well, but app `0.2.3` does not know them and no feature names them yet: leave them out of a kit until they have a row in `catalog/features.tsv`.

Active gates beyond `0.2.3`:

- `nvn2.mesh` (`0.3.0`, empty `keys`): NVN2 mesh shader recording and replay (Switch 2 runtime capability).
- `nvn2.dlss` (`0.3.0`, empty `keys`): NVN2 DLSS stand-in upscaler replay (Switch 2 runtime capability).
- `kit.code_word` (`0.3.0`, key `code_word`): startup `code_word` patch rows.
- `kit.ram_saver` (`0.3.0`, key `ram_saver`): automatic RAM saver default on devices with 16 GiB RAM or less (`ram_saver\ton`).
- `arch.arm32` (`0.3.0`, key `arch`): 32-bit ARM (AArch32) game execution.
- `hid.vibration-session` (`0.3.0`, empty `keys`): host `hid` vibration-session HLE (`Begin/EndForcedVibrationSession`).
- `friends.play-history-key` (`0.3.0`, empty `keys`): host friends play history key without co-op node (`peanuts-native#3777`).
- `rewriter.jump-masked-tbnz` (`0.3.0`, empty `keys`): NSO rewriter masked `tbnz` jump-table recognizer (`peanuts-native#856`).
- `movies.eos-last-time` (`0.3.0`, empty `keys`): movie decoder end-of-stream last frame timestamp fix (`peanuts-native#1311`).
- Existing keys already accepted by `pnk-crates` (`needs_firmware_fonts`, `guest_vulkan`, `ue_malloc`, `d16_pass_end`, `push_desc_qcom_old`) are tracked per game in [catalog/game-features.tsv](../../catalog/game-features.tsv) and [game-features.md](../players/game-features.md).
