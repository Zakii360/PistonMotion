# Native implementation plan

This is the engineering plan for the requested vanilla piston animation on Windows Bedrock without LeviLamina. None of the native renderer phases are represented as complete.

## Current implementation status (11 December 2026)

- The standalone `preload-native` package manifest and Windows DLL bootstrap now exist.
- The bootstrap logs the game executable PE version to `%LOCALAPPDATA%\\PistonMotion\\native.log`.
- The fractional segment interpolation and block push-handover timeline have been added from OptiPiston v0.5.0 under AGPL-3.0.
- The native timeline tests pass locally in the Linux CMake build.
- The Windows DLL and `.mcmod` package are built by the Windows GitHub Actions job.
- **Not implemented:** no Bedrock render hook is installed, so this milestone has no visible piston effect. The bootstrap explicitly logs that vanilla rendering is unchanged.

## Target architecture

```text
Minecraft Bedrock 26.70 (Windows x64)
          |
LeviLauncher preload-native loader
          | loads
PistonMotion.dll (no LeviLamina dependency)
          |
Version adapter + safe hook lifecycle
          |
Piston event/state observer
          |
Push timeline (fractional block positions)
          |
Moving-block render interception
          |
Native moving meshes suppressed + replacement meshes drawn
```

## Phase 1: Loader and build foundation

- [x] Build a Windows x64 DLL without linking LeviLamina.
- [x] Package it with `type: \"preload-native\"` for LeviLauncher.
- [x] Add a standalone fractional interpolation and push-handover core with tests.
- [ ] Verify the DLL actually loads in a real Windows Bedrock 26.70 instance through LeviLauncher.

## Phase 2: 26.70 reverse-engineering adapter

- Identify the piston moving-block actor lifecycle and render entry points in the 26.70 executable.
- Resolve targets with version-specific signatures and structural validation, not guessed fixed RVAs.
- Establish hook ordering, calling conventions, thread ownership, object lifetime, and teardown rules.
- Add a diagnostics mode that records push/pull events and native render object identity without changing output.

**Acceptance:** stable diagnostics over repeated piston extend/retract cycles, with no crashes, corrupted block states, or missing native rendering.

## Phase 3: Timeline integration

- Track each moving block's source position, destination position, direction, piston identity, and event tick.
- Interpolate from source to destination using render-frame time, independent of world tick progression.
- Support piston extension and retraction, sticky-piston pulls, chained pushes, interrupted movement, and re-push policies.
- Keep block state and redstone/piston simulation entirely native.

**Acceptance:** unit tests for timeline boundaries, reverse movement, chained pushes, mid-animation interruption, and expiration/remesh hand-off.

## Phase 4: Render replacement

- Intercept the native moving-block render path before it submits the original moving geometry.
- Preserve block type/state, UVs, tint, lighting, and render layers.
- Draw each moving block at its fractional interpolated world position.
- Ensure the original mesh is not drawn at the same time.
- Keep the real destination block hidden only until the chunk has rebuilt and the moving copy can hand off cleanly.
- Handle opaque, alpha-tested, translucent, waterlogged, and biome-tinted blocks.

**Acceptance:** the game shows exactly one copy of each moving block, at the expected fractional location, across supported render modes. World collision and block state remain native.

## Phase 5: Compatibility and stress validation

- Test ordinary pistons and sticky pistons in all six directions.
- Test full push limits, slime/honey-connected blocks, gravity blocks, block entities, and rejected pushes.
- Test a piston being pushed, chained pistons, rapid redstone pulses, interruption, and re-push.
- Test lighting changes, chunk unload/reload, chunk remeshing, world leave/rejoin, pause/resume, and device reset.
- Test at multiple frame rates and in singleplayer first. Multiplayer behavior must be explicitly tested before being claimed.

**Acceptance:** no persistent ghost blocks, duplicate geometry, gaps, visual snapping at hand-off, changed redstone timing, or crashes in the supported 26.70 build.

## Phase 6: Distribution

- Package `PistonMotion.dll` and its `preload-native` manifest in `.mcmod` for LeviLauncher.
- Keep the existing `.mcpack` clearly labelled as an event probe only.
- Publish the exact tested Bedrock build number, architecture, install steps, license, and known limitations.

**Acceptance:** a clean Windows Bedrock 26.70 instance loads the DLL through LeviLauncher without LeviLamina and reproduces the smooth motion tests.

## Licensing

The native timeline core is derived from OptiPiston and is AGPL-3.0. The native module is distributed under AGPL-3.0. The Behavior Pack diagnostic remains MIT-licensed.
