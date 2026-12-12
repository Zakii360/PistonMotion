# PistonMotion

PistonMotion smooths the visual movement of **vanilla Bedrock pistons and the vanilla blocks they push**. It is a client-side rendering mod for Minecraft Bedrock on Windows x64.

## Current implementation

- Hooks the native vanilla block-actor render dispatcher in Bedrock 26.70.1.
- Time-filters the world-space draw position of vanilla moving-block actors.
- Time-filters the vanilla piston-arm progress values while the native piston-arm renderer draws, then restores the game's values.
- Keeps game block state, collision, server communication, and redstone timing unchanged.
- Uses AMML as the loader. It does not require LeviLamina.

There are no custom piston blocks, armor stands, falling-block proxies, or duplicate entity models.

## Install

1. Install the [AMML launcher](https://github.com/Alaydriem/amml/releases/latest) and create/select a Bedrock 26.70.1 instance.
2. Download the `PistonMotion-AMML-26.70.1` artifact from [GitHub Actions](https://github.com/Zakii360/PistonMotion/actions).
3. Extract it, then copy `@zakii360` into `<instance>\\mods\\amml\\`.
4. Launch the AMML instance and enable PistonMotion in the mod manager.

Detailed steps are in [native/amml/README.md](native/amml/README.md).

## Build

The AMML renderer mod is in `native/amml/`. It is built for Windows x64 using the AMML 26.70.1 SDK. Its CI job compiles the DLL, runs unit tests, and packages the installable mod folder.

The separate `behavior_pack/` project remains an optional diagnostic pack for logging piston activation events; it is not required by the rendering mod and does not implement the animation.

## Licensing

The native renderer module uses AMML's SDK (BSD-3-Clause) and the piston timing logic derived from OptiPiston (AGPL-3.0). The native module is AGPL-3.0. The optional Behavior Pack diagnostic remains MIT-licensed.
