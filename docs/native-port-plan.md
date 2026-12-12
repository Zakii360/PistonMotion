# Native implementation plan

## Implemented

- AMML 26.70.1 is the loader. The Windows x64 DLL does not link LeviLamina.
- A hook is installed on `LevelRenderer.renderLevel` to count rendered frames.
- A hook is installed on the camera-relative overload of `BlockActorRenderDispatcher.render`.
- The actual vanilla `MovingBlockActor` draw position is filtered in world space, keyed by cell position to survive actor-instance rebuilds, and converted back to camera-relative coordinates.
- The actual vanilla piston-arm progress fields (`mProgress`, `mLastProgress`) are temporarily filtered during the native render call and restored immediately afterward.
- `BaseActorRenderContext::mImpl` and `BlockActor::mPosition` are resolved from AMML's Bedrock build data.
- Runtime log messages report when the frame hook and the two vanilla actor-render paths have been reached.
- GitHub Actions has passed the Rust tests, Windows x64 DLL build, and AMML package step.

## Still requires live-game validation

CI cannot render Minecraft. The actual visual effect must still be inspected in Bedrock 26.70.1. In particular:

- Extension and retraction in all six directions.
- Sticky-piston pulls and rapid reversals.
- Chained/slime/honey pushes.
- Pistons being pushed by other pistons.
- The handoff from a moving-block actor to the final world mesh.
- 30, 60, 120, and uncapped frame rates.
- World leave/rejoin and chunk unload/remesh stability.

## Runtime guardrails

- Hook targets and two object-field offsets are resolved through AMML's version data.
- The 26.70.1 piston progress offsets are only modified when their values are finite and within the expected range.
- The native original renderer is always called when a target pointer or data check is not usable.
- Piston progress values are restored immediately after the renderer call.

The mod should not be called visually verified until the live-game tests above pass.
