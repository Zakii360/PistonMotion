# PistonMotion for AMML

This is the native renderer mod for Minecraft Bedrock Windows x64. It keeps actual vanilla piston arms, actual vanilla `MovingBlockActor` instances, vanilla block state, and native redstone timing. It does not replace pistons with custom blocks or entities.

## Compatibility

- Minecraft Bedrock 26.70.1
- AMML 26.70.1
- Windows x64
- No LeviLamina dependency

## What it changes

- Hooks the vanilla `BlockActorRenderDispatcher.render` path.
- For `MovingBlockActor` (BlockActorType 19), applies a time-based filter to the world-space render position, then converts it back to the current camera-relative position. Camera motion is not filtered.
- For `PistonBlockActor` (BlockActorType 18), temporarily filters the vanilla `mProgress` / `mLastProgress` values while the native piston-arm renderer runs, and restores the game's original values immediately afterward.
- Uses the native block actor and renderer. It does not spawn proxies or alter block placement, collision, piston state, or redstone simulation.

The filter uses render-frame elapsed time rather than a fixed number of game ticks. Its time constants are at the top of `src/lib.rs`.

## Install

1. Install the [AMML launcher](https://github.com/Alaydriem/amml/releases/latest) and create or select a Minecraft Bedrock 26.70.1 instance.
2. Close Minecraft.
3. Download the `PistonMotion-AMML-26.70.1` artifact from the latest successful GitHub Actions run and extract it.
4. Copy the `@zakii360` folder into `<instance>\\mods\\amml\\` so the final path is `<instance>\\mods\\amml\\@zakii360\\pistonmotion\\`.
5. Launch that AMML instance and enable PistonMotion in the AMML mod manager if it is not enabled automatically.

## Log

The AMML mod log should report `PistonMotion renderer hooks installed.` If an entry cannot be resolved for the running game build, the mod refuses to enable rather than using a hard-coded address.

## Build

Requires Rust 1.98+ and the MSVC x64 toolchain:

```powershell
cargo test --manifest-path native/amml/Cargo.toml
cargo build --release --manifest-path native/amml/Cargo.toml
```

The DLL is written under `target/release/zakii360_pistonmotion.dll` when building in the crate directory.

## Important testing note

This is the first live-render integration, not yet a user-tested release. The offsets used for `BaseActorRenderContext::mImpl`, `PistonBlockActor::mProgress`, and `PistonBlockActor::mLastProgress` are derived from the 26.70.1 class layouts. Verify visual behavior and crash stability in a disposable world before using it in important worlds. The hook fails closed when the progress bytes are outside the expected 0-to-1 range.
