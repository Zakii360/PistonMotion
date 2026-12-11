# PistonMotion native module

This folder is the Windows x64 native-mod foundation for the vanilla piston renderer port. It targets LeviLauncher's `preload-native` loader and has no LeviLamina dependency.

## Current milestone

The DLL bootstrap and platform-independent fractional interpolation / push-handover core are implemented. When loaded, the DLL writes `%LOCALAPPDATA%\\PistonMotion\\native.log` and records the game executable's PE version when Windows exposes it. The copied core includes the segment interpolation and single-drawer handover state machine.

**The renderer adapter is not implemented yet.** This DLL does not hook `MovingBlockActorRenderer`, suppress native moving-block rendering, or change piston visuals. The log says so explicitly. Importing it is currently a loader/bootstrap test only, not the finished piston mod.

## Build

Use Visual Studio 2022 Build Tools with the x64 C++ workload and CMake:

```powershell
cmake -S native -B build/native -A x64
cmake --build build/native --config Release --parallel
ctest --test-dir build/native -C Release --output-on-failure
```

On Windows, the DLL is written to `build/native/package/PistonMotion.dll`.

## Import in LeviLauncher

1. Download `PistonMotion-native-0.1.0.mcmod` from the successful native GitHub Actions job.
2. In LeviLauncher, open the Windows instance's Mods page and select Import.
3. Import the `.mcmod` archive.
4. Launch the instance and inspect `%LOCALAPPDATA%\\PistonMotion\\native.log`.

The manifest uses `type: "preload-native"`. LeviLauncher loads this DLL before gameplay; LeviLamina is not a dependency. This package is Windows x64 only.

## Licensing

The timeline core under `core/` is derived from OptiPiston v0.5.0 and is covered by AGPL-3.0. The native bootstrap is distributed as part of the same AGPL-3.0 native module. See `AGPL-3.0.txt`. The separate Behavior Pack probe remains under the repository's MIT license.
