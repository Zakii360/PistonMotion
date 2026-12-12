# PistonMotion

PistonMotion is a Windows x64 client-side Bedrock mod prototype for smoothing the rendering of **vanilla piston arms and vanilla moving blocks**. It does not replace pistons with custom blocks or entity proxies.

## Current status

- The AMML 26.70.1 renderer module compiles for Windows x64.
- It hooks the vanilla `BlockActorRenderDispatcher.render` path.
- It applies a time-based visual filter to the actual vanilla `MovingBlockActor` draw position.
- It temporarily filters the actual vanilla `PistonBlockActor` progress values during its native renderer call, then restores the game's original values.
- It resolves `BaseActorRenderContext::mImpl` and `BlockActor::mPosition` through AMML's version data and uses checked Bedrock 26.70.1 piston progress offsets.
- It does not change block state, collision, redstone logic, server communication, or piston timing.

**CI has successfully compiled and packaged the Windows DLL. The visual effect has not yet been verified in a live Bedrock session.** The next validation is an in-game test of extension, retraction, sticky pulls, and block handoff. The mod logs when its frame hook and the two vanilla actor-render paths are reached.

## Install the native mod

1. Install the [AMML launcher](https://github.com/Alaydriem/amml/releases/latest).
2. Create or select a Minecraft Bedrock **26.70.1** instance.
3. Download the `PistonMotion-AMML-26.70.1` artifact from the [successful GitHub Actions run](https://github.com/Zakii360/PistonMotion/actions/runs/48908484312).
4. Extract the archive and copy the `@zakii360` folder into `<instance>\\mods\\amml\\`.
5. Launch the instance and enable PistonMotion in the AMML mod manager.

Detailed instructions and runtime log checks are in [native/amml/README.md](native/amml/README.md).

AMML is the loader. **LeviLamina is not required.** The native module is Windows x64 only.

## Optional diagnostic pack

The separate `behavior_pack/` project is an optional `.mcpack` that logs piston activation events. It is not required by the native mod and does not implement the animation.

## Build

The renderer module lives in `native/amml/` and uses the AMML 26.70.1 SDK. CI runs its Rust tests, builds the Windows x64 DLL, packages the AMML mod folder, and uploads the artifact.

## Licensing

The native module is AGPL-3.0. Its timeline logic is derived from OptiPiston v0.5.0, also AGPL-3.0. The AMML SDK is BSD-3-Clause. The optional Behavior Pack diagnostic remains MIT-licensed.
