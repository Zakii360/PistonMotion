# PistonMotion

A Bedrock Behavior Pack and GitHub Actions packaging pipeline for inspecting piston activation events.

> **Important limitation:** this pack does not make vanilla piston block animations smoother. Bedrock's supported Behavior Pack / Resource Pack interfaces do not expose a hook to replace the native moving-block renderer, hide vanilla block meshes, or alter the client's per-frame piston interpolation. This repository is a real, installable Script API event probe, not a substitute for a native client renderer.

## Why this is not the full OptiPiston-style effect

The Script API exposes `world.afterEvents.pistonActivate`, the expansion/retraction flag, and the piston component's attached-block queries. Those APIs run at the world/script layer. Resource Pack render controllers select geometry, materials, textures, and visibility for entities; they do not replace the engine's native moving-block actor renderer for arbitrary vanilla blocks.

A true OptiPiston-style result requires code inside the Bedrock client rendering path. That cannot be distributed as a `.mcpack` and activated merely by adding it to a world. Avoiding LeviLamina is possible only by choosing a different native client integration/loading method, not by converting the renderer hook into a pack.

## What this pack does

- Subscribes to `world.afterEvents.pistonActivate`.
- Reads `event.piston` and `event.isExpanding`.
- Reads `getAttachedBlocks()` and `getAttachedBlocksLocations()`.
- Logs the piston location, facing direction, dimension, tick, and attached-block snapshot to the content log.
- Uses stable `@minecraft/server` `2.12.0` and does not require the Beta APIs experiment.

It deliberately does not spawn armor stands, falling blocks, or duplicate block proxies. Those would not render arbitrary blocks faithfully and could create visual duplicates or world-state corruption.

## Repository layout

```text
PistonMotion-Pack/
├── .github/
│   └── workflows/
│       └── build.yml
├── behavior_pack/
│   ├── manifest.json
│   ├── pack_icon.png
│   └── scripts/
│       └── main.js
├── scripts/
│   ├── package-pack.mjs
│   └── validate-pack.mjs
├── package.json
└── README.md
```

## Build locally

Requirements: Node.js 22+. On Linux/macOS, the `zip` command is required; on Windows, the script uses built-in PowerShell `Compress-Archive`.

```bash
npm test
node --check behavior_pack/scripts/main.js
npm run package
```

The output is written to `dist/PistonMotion-0.1.0.mcpack`.

## Build with GitHub Actions

The workflow runs on pushes to `main`, pull requests, manual dispatch, and version tags matching `v*.*.*`.

- Every successful build uploads one `.mcpack` artifact.
- Pushing a tag such as `v0.1.0` also creates a GitHub Release with the `.mcpack` attached.

## Install the diagnostic pack

1. Download the `.mcpack` from the Actions artifact or a GitHub Release.
2. Open the file with Minecraft Bedrock.
3. Activate **PistonMotion Event Probe** in a world's Behavior Packs.
4. Activate a piston and inspect the Minecraft content log for `[PistonMotion]` entries.

No Resource Pack or Beta APIs experiment is required. The diagnostic logs are not shown in the in-game chat.

## Compatibility

The manifest targets the stable `@minecraft/server` `2.12.0` API and sets a minimum engine version of `1.26.70`. Use a game version that exposes that stable API.

## License

MIT. This repository contains an independent Script API diagnostic and does not include source code from the AGPL-3.0 OptiPiston project.
