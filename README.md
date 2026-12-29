# WILD FOREST — Rust + Bevy starter

This is the first source-code prototype for the WILD FOREST project.

## Included in this prototype
- Bevy 3D forest test scene.
- Five-slot hotbar concept.
- Resource counters (wood, stone, berries, apples, meat).
- Crafting recipes with material checks.
- Build recipes for walls and floors.
- Tool progression: wooden axe/pickaxe, stone axe/pickaxe, stone sword.
- Keyboard camera movement on Windows.

## Run on Windows
1. Install Rust using the official Rust installer: https://rustup.rs/
2. Install the required graphics drivers.
3. Extract this folder.
4. Open a terminal in this folder and run:
   `cargo run`

The first build downloads Bevy dependencies and can take some time.

## Android
This source is not yet an installable APK. Android needs the Android SDK/NDK, Rust Android target, linker configuration, and touch controls. Those need to be configured and tested on an Android build machine before an APK can be produced.

## Important prototype note
The current buttons simulate collecting resources so the crafting and build menus can be tested. They are not yet connected to chopping individual trees, mining rocks, or placing 3D building pieces in the world. Those are the next gameplay systems to implement.
