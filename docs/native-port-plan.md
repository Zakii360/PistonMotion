# Native implementation plan

## Implemented in this milestone

- AMML 26.70.1 is now the target loader, replacing the earlier standalone bootstrap-only package.
- A renderer detour is installed on `BlockActorRenderDispatcher.render`.
- A frame counter is installed on `LevelRenderer.renderLevel` so animation timing uses rendered frames, not redstone ticks.
- Vanilla moving-block actor positions are filtered in world space. The camera target is added before filtering and subtracted afterward, preventing camera rotation/translation from being mistaken for block motion.
- Vanilla piston-arm `mProgress` and `mLastProgress` are temporarily overridden during the native render call and restored immediately afterward.
- Unit tests cover the time-based interpolation helper.

## Known validation gap

CI can verify Rust compilation, package layout, and the pure interpolation tests. It cannot prove the visual result inside a live Bedrock process. The 26.70.1 offsets for `BaseActorRenderContext::mImpl` (+0xA8), its camera target (+0x20), and the PistonBlockActor progress fields (+0xFC, +0x100) are taken from current public class layouts and still need an in-game validation pass on a disposable world.

## Remaining visual QA

- Piston extension/retraction in all six directions.
- Sticky pulls, chained/slime pushes, and pistons moved by pistons.
- Rendering at 30, 60, 120, and uncapped frame rates.
- Ensure the hand-off to the world mesh does not leave a gap or duplicate image.
- Confirm camera motion is unaffected and no progress-state writes persist after the render call.
- Confirm no crashes on world leave/rejoin, chunk unload, or rapid redstone activation.

## Compatibility and licensing

The mod is built against AMML 26.70.1. It does not link LeviLamina. The native module is AGPL-3.0 because its interpolation model derives from OptiPiston; see `native/AGPL-3.0.txt`. The optional behavior pack remains MIT-licensed.
