# PistonMotion

PistonMotion is a Minecraft Bedrock piston-rendering project. It keeps vanilla pistons and vanilla pushed blocks as the target. The repository contains two separate deliverables: a world-installable event probe and a Windows native-mod bootstrap.

## Current status

- **Behavior Pack Event Probe:** installable `.mcpack` that observes `world.afterEvents.pistonActivate` and logs piston activation details. It does not change visuals.
- **Native bootstrap:** Windows x64 `preload-native` DLL for LeviLauncher, with the fractional interpolation and push-handover core. It has no LeviLamina dependency.
- **Vanilla renderer integration:** not implemented yet. The native bootstrap does not currently hook or replace the moving-block render path, so it does not make pistons look smoother yet.

The target effect is to animate the actual vanilla piston arm and the actual vanilla moving blocks at render-frame precision while leaving block state and redstone timing native. Custom pistons, armor stands, falling-block proxies, and replacement block entities are not the target.

## Why a pack alone cannot do it

The stable Script API exposes piston activation after it occurs. It does not expose the native moving-block renderer or a way to override per-frame interpolation of arbitrary vanilla blocks. Resource Pack animation controllers animate authored entity models; they do not replace the vanilla renderer for moving blocks.

A real vanilla-renderer solution therefore needs native code in the Windows Bedrock client. LeviLauncher's `preload-native` loader can load a standalone DLL without LeviLamina. This is a loader path, not a rendering API; the game-specific render adapter still has to be implemented and validated.

## Install the diagnostic pack

1. Download the `.mcpack` artifact from the latest successful GitHub Actions run.
2. Open it with Minecraft Bedrock.
3. Activate **PistonMotion Event Probe** in a world's Behavior Packs.
4. Activate or retract a piston and inspect the Minecraft content log for `[PistonMotion]` entries.

This is diagnostic only. It does not smooth the piston.

## Native module

See [native/README.md](native/README.md) for the standalone DLL bootstrap, build instructions, and LeviLauncher import steps. The Actions workflow creates `PistonMotion-native-0.1.0.mcmod`; importing it currently verifies the loader path and writes a version log, but does not modify piston rendering yet.

The implementation research is in [the native feasibility assessment](docs/native-port-assessment.md) and [the implementation plan](docs/native-port-plan.md).

## Build the Behavior Pack locally

Requirements: Node.js 22+. On Linux/macOS, the `zip` command is required; on Windows, the packager uses PowerShell's built-in `Compress-Archive`.

```bash
npm test
node --check behavior_pack/scripts/main.js
npm run package
```

## References

- [Microsoft: WorldAfterEvents](https://learn.microsoft.com/en-us/minecraft/creator/scriptapi/minecraft/server/worldafterevents?view=minecraft-bedrock-stable)
- [Microsoft: Animations vs. Animation Controllers](https://learn.microsoft.com/en-us/minecraft/creator/documents/animationsvscontrollers?view=minecraft-bedrock-stable)
- [LeviLauncher: How Mods Are Loaded](https://levimc.org/LeviLauncher/concepts/mod-loading)
- [OptiPiston reference implementation](https://github.com/wo55555/OptiPiston)

## Licensing

The Behavior Pack probe and its packaging scripts are MIT-licensed. The native module and the copied timeline core are AGPL-3.0 because the core is derived from OptiPiston v0.5.0. See [native/AGPL-3.0.txt](native/AGPL-3.0.txt).
