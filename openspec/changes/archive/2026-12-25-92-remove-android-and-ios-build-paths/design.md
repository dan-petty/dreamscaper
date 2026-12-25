# Design

## Decisions

- **Delete the build paths and keep the planned entry.** The script and the manifest offer only builds that work, and the README and `docs/architecture.md` keep the direction of the project.
- **Let the default branch of `scripts/build.sh` answer the deleted names.** It passes the name to `cargo build --target`, which fails for `android` and `ios`. `set -e` then stops the script before its last line.

## Rejected alternatives

- **Build the mobile targets.** This needs a `cdylib` library, a `#[bevy_main]` entry, the Android SDK and NDK, a Gradle project, an Xcode project and two CI jobs. The game draws no tile and no unit yet (#11), so a mobile app has nothing to show.
- **Keep the two features as reserved names.** The feature `ios` changes nothing, and no build uses `android`. A mobile app needs a new layout, which can add the feature that it uses.
- **Refuse the names `android` and `ios` with a message in `scripts/build.sh`.** Cargo already gives an error, and the extra branch would keep the two names in the script.
