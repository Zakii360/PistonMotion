# Native port assessment

Research checked on 11 December 2026.

## Executive finding

Vanilla piston smoothing is not implementable as a normal Bedrock Behavior Pack or Resource Pack. It requires control of the Windows Bedrock client's native render path. A no-LeviLamina loading route exists through LeviLauncher's separate `preload-native` loader, but no working standalone PistonMotion renderer has been built yet.

## Findings

### 1. The Script API is observational, not a render override

Microsoft documents `world.afterEvents.pistonActivate` as an after-event that fires when a piston expands or retracts. The event supplies the piston component and expansion state. It does not expose the game's frame renderer or a way to replace the native moving block actor. This makes it appropriate for diagnostics and event timing, not for fractional, per-frame mesh movement.

Microsoft's animation-controller documentation describes animation of entity bones and authored animation data. It is not a way to replace arbitrary vanilla block meshes. A custom piston entity/block can be animated in a pack, but that would be a separate buildable mechanism, not an animation override for every ordinary piston and every block it pushes.

### 2. Current game version

Minecraft Bedrock 26.70 was released on 8 December 2026. The existing diagnostic pack targets `@minecraft/server` 2.12.0 and a minimum engine version of 1.26.70, so it is aligned with that stable game line.

### 3. OptiPiston proves the effect, but not the requested deployment

[OptiPiston](https://github.com/wo55555/OptiPiston) is the closest working implementation found. Its README describes a 2 to 4 game-tick timeline that redraws piston arms and pushed blocks while leaving native block state, piston progress, and redstone timing unchanged.

The inspected v0.5.0 source advertises compatibility only with Bedrock/LeviLamina lines 26.10, 26.20, 26.30, 26.40, 26.50, and 26.60. Its `xmake.lua` has no 26.70 target. `PistonHooks.cpp` is approximately 8,533 lines and the mod is built against LeviLamina headers and its build package. The hook file is only one part of the port: the mod also relies on LeviLamina's event lifecycle, memory utilities, command/configuration, logging, and runtime integration.

Changing OptiPiston's manifest from `native` to `preload-native` is therefore not a valid port. The loader would load the DLL, but the DLL would still expect LeviLamina's runtime and APIs.

OptiPiston is AGPL-3.0. Reusing or modifying its implementation requires preserving that license and publishing the corresponding source under its terms. This repository does not copy OptiPiston code.

### 4. A separate loader can satisfy the no-LeviLamina constraint

[LeviLauncher documents its own native loader](https://levimc.org/LeviLauncher/concepts/mod-loading). On Windows x64, it loads mod DLLs whose `manifest.json` declares `type: "preload-native"`. This is distinct from the LeviLamina mod loader. A standalone implementation can therefore be loaded without LeviLamina.

Example of the loader manifest shape documented by LeviLauncher:

```json
{
  "name": "PistonMotion",
  "entry": "PistonMotion.dll",
  "version": "0.1.0",
  "type": "preload-native",
  "author": "Zakii360"
}
```

This file only tells LeviLauncher to load a DLL. It does not provide a C++ SDK, identify Bedrock function addresses, hook the moving-block render pass, or make an incompatible DLL safe.

### 5. AMML is not a ready replacement for the missing render hook

[AMML](https://github.com/Alaydriem/amml) is a Rust-based Windows Bedrock mod loader/SDK with 26.70-era support. Its stable API includes a `WorldRendered` event that is raised **after** the game's level render pass. It can build meshes using the game's block tessellator and draw them on a world canvas, but those facilities alone do not hide or replace the native moving-block meshes already rendered in that pass.

AMML also exposes block-entity ghost rendering, which applies to block entities such as chests and signs. It is not a generic renderer for moving arbitrary block meshes. Based on the inspected public API, AMML does not currently remove the requirement for a lower-level native hook to implement the requested behavior.

## Recommended implementation route

Build a standalone Windows x64 DLL for LeviLauncher's `preload-native` loader. Target Bedrock 26.70 explicitly. Reimplement or port the necessary render interception and timeline functionality, with version-checked signatures and safe failure behavior. Do not try to emulate native moving blocks with entities or tick-based scripts.

This is a substantial native reverse-engineering and validation task. The project should not be called complete until the 26.70 DLL has been exercised in a real Windows Bedrock client and verified for extending, retracting, sticky pulls, interrupted/re-pushed blocks, and chunk remesh hand-off.

## Sources

- [Minecraft Bedrock 26.70 changelog](https://www.minecraft.net/en-us/article/minecraft--bedrock-edition-26-70-changelog)
- [Microsoft Learn: WorldAfterEvents](https://learn.microsoft.com/en-us/minecraft/creator/scriptapi/minecraft/server/worldafterevents?view=minecraft-bedrock-stable)
- [Microsoft Learn: Animations vs. Animation Controllers](https://learn.microsoft.com/en-us/minecraft/creator/documents/animationsvscontrollers?view=minecraft-bedrock-stable)
- [LeviLauncher: How Mods Are Loaded](https://levimc.org/LeviLauncher/concepts/mod-loading)
- [OptiPiston repository](https://github.com/wo55555/OptiPiston)
- [AMML repository](https://github.com/Alaydriem/amml)
