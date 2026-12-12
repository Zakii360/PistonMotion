# PistonMotion for AMML

This is the Windows x64 native renderer mod for Minecraft Bedrock 26.70.1. It targets actual vanilla piston arms and actual vanilla `MovingBlockActor` instances. It does not replace pistons with custom blocks, armor stands, falling-block proxies, or duplicate models.

## Compatibility

- Minecraft Bedrock 26.70.1
- AMML 26.70.1
- Windows x64
- No LeviLamina dependency

## What it does

- Hooks `LevelRenderer.renderLevel` to identify render frames.
- Hooks the vanilla `BlockActorRenderDispatcher.render` overload that receives a camera-relative `renderPos` and world `BlockPos`.
- For `MovingBlockActor` (type 19), smooths the camera-relative draw position in world space, then converts it back using the current camera target. It tracks by world cell so a block-actor pointer rebuild does not immediately reset its visual position.
- For `PistonBlockActor` / piston arms (type 18), temporarily filters native `mProgress` and `mLastProgress` values while the native arm renderer executes, then restores the original values immediately afterward. It tracks by piston block position.
- Resolves `BaseActorRenderContext::mImpl` and `BlockActor::mPosition` through AMML's build data. The piston progress fields are based on the Bedrock 26.70.1 class layout and checked at runtime before modification.
- Uses elapsed render time, not fixed game ticks, so the filter behaves consistently across frame rates.

The renderer is still the game's own renderer and the moving blocks are still the game's own actors. Block state, collision, redstone simulation, network traffic, and piston timing are not modified.

## Install

1. Install the [AMML launcher](https://github.com/Alaydriem/amml/releases/latest).
2. Create or select a Windows Bedrock 26.70.1 instance.
3. Close Minecraft.
4. Download the `PistonMotion-AMML-26.70.1` artifact from the [latest successful workflow run](https://github.com/Zakii360/PistonMotion/actions).
5. Extract the archive and copy the `@zakii360` folder into `<instance>\\mods\\amml\\`. The final path should be `<instance>\\mods\\amml\\@zakii360\\pistonmotion\\`.
6. Launch that AMML instance and enable PistonMotion in the mod manager.

## Check the log

The AMML mod log should report:

- `PistonMotion renderer hooks installed.`
- `LevelRenderer.renderLevel detour is active.`
- `Vanilla MovingBlockActor reached; position smoothing is active.` when a piston moves a block.
- `Vanilla PistonBlockActor reached; arm progress smoothing is active.` when a piston arm renders.

The actor messages are emitted once each. Their presence confirms the corresponding render paths were reached, not that the visual result has passed final QA.

## Build

Requires Rust 1.98+ and the MSVC x64 toolchain:

```powershell
cargo test --manifest-path native/amml/Cargo.toml
cargo build --release --target x86_64-pc-windows-msvc --manifest-path native/amml/Cargo.toml
```

## Validation status

GitHub Actions has successfully run the unit tests, built the Windows x64 DLL, and packaged the AMML mod. The visual integration has not yet been verified in a live Minecraft client. Test it in a disposable world before using an important world, especially sticky pulls, chain pushes, and rapid reversals. If the game version or layout does not match, the mod should fail to enable or skip modifying values rather than apply a guessed address.

## Licensing

The native module is AGPL-3.0. Its timeline logic is derived from OptiPiston v0.5.0 and remains AGPL-3.0. See [`../AGPL-3.0.txt`](../AGPL-3.0.txt).
