# PistonMotion

PistonMotion is a Minecraft Bedrock piston-rendering project. The repository currently provides an installable **piston event probe** and a GitHub Actions build for its `.mcpack`. It does **not** yet smooth vanilla piston movement.

## What is and is not possible

A normal Behavior Pack or Resource Pack cannot take control of the vanilla moving-block renderer, hide its native moving-block meshes, or change the client's per-frame piston interpolation. The stable Script API event `world.afterEvents.pistonActivate` fires when a piston expands or retracts, but it is an after-event, not a render hook. Resource Pack animation controllers animate authored entities and custom content; they do not replace the native renderer for arbitrary vanilla blocks.

That means a world-installable `.mcpack` cannot deliver the requested OptiPiston-style effect for ordinary vanilla pistons. The diagnostic pack is the useful pack-side piece, not the finished animation.

### A no-LeviLamina route does exist for Windows

LeviLauncher has its own native DLL loader. Its `preload-native` mod type loads a Windows x64 DLL into the Bedrock process before gameplay. That loader is separate from LeviLamina, so a standalone DLL can be loaded without installing LeviLamina. However, this is only a loading mechanism. It does not supply rendering hooks or make an existing LeviLamina mod compatible automatically.

OptiPiston is a working reference for the actual effect, but its current release targets Bedrock/LeviLamina 26.10 through 26.60. Its build configuration has no 26.70 adapter, and its native implementation depends on LeviLamina APIs. Simply changing its manifest to `preload-native` will not work. A separate native port is required for the current 26.70 client.

See [the native port assessment](docs/native-port-assessment.md) for the research and [the implementation plan](docs/native-port-plan.md) for the next engineering steps.

## What the current pack does

- Subscribes to `world.afterEvents.pistonActivate`.
- Reads `event.piston` and `event.isExpanding`.
- Reads `getAttachedBlocks()` and `getAttachedBlocksLocations()`.
- Logs piston location, facing direction, dimension, tick, and attached-block details to the content log.
- Targets stable `@minecraft/server` `2.12.0`, with minimum engine version `1.26.70`.

It intentionally does not spawn armor stands, falling blocks, or duplicate block proxies. Those cannot faithfully reproduce arbitrary vanilla block states and would risk visual duplicates or world-state problems.

## Install the diagnostic pack

1. Download the `.mcpack` artifact from the latest successful GitHub Actions run or from a GitHub Release.
2. Open the file with Minecraft Bedrock.
3. Activate **PistonMotion Event Probe** in a world's Behavior Packs.
4. Activate and retract a piston, then inspect the Minecraft content log for `[PistonMotion]` entries.

No Resource Pack or Beta APIs experiment is required. This pack observes piston events. It does not modify visuals, redstone timing, or world state.

## Build locally

Requirements: Node.js 22+. On Linux/macOS, the `zip` command is required; on Windows, the script uses PowerShell's built-in `Compress-Archive`.

```bash
npm test
node --check behavior_pack/scripts/main.js
npm run package
```

The output is written to `dist/PistonMotion-0.1.0.mcpack`.

## Build with GitHub Actions

The workflow runs on pushes to `master` or `main`, pull requests, manual dispatch, and version tags matching `v*.*.*`. The default branch is `master`.

- Every successful build uploads one `.mcpack` artifact.
- Pushing a tag such as `v0.1.0` also creates a GitHub Release with the `.mcpack` attached.

## References

- [Microsoft: piston activation after-event](https://learn.microsoft.com/en-us/minecraft/creator/scriptapi/minecraft/server/worldafterevents?view=minecraft-bedrock-stable)
- [Microsoft: animation controllers](https://learn.microsoft.com/en-us/minecraft/creator/documents/animationsvscontrollers?view=minecraft-bedrock-stable)
- [LeviLauncher: how mods are loaded](https://levimc.org/LeviLauncher/concepts/mod-loading)
- [OptiPiston source repository](https://github.com/wo55555/OptiPiston)

## License

The Behavior Pack diagnostic and packaging scripts in this repository are MIT-licensed. No OptiPiston source code is included. Any future implementation derived from OptiPiston must comply with its AGPL-3.0 license and provide the corresponding source code.
