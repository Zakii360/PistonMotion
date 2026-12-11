import { system, world } from "@minecraft/server";

const FACING_NAMES = Object.freeze({
  0: "down",
  1: "up",
  2: "north",
  3: "south",
  4: "west",
  5: "east"
});

function copyLocation(location) {
  return {
    x: location.x,
    y: location.y,
    z: location.z
  };
}

function readAttachedBlocks(piston) {
  try {
    return piston.getAttachedBlocks().map((block) => ({
      typeId: block.typeId,
      location: copyLocation(block.location)
    }));
  } catch (error) {
    console.warn(`[PistonMotion] getAttachedBlocks() failed: ${error}`);
    return [];
  }
}

function readAttachedBlockLocations(piston) {
  try {
    return piston.getAttachedBlocksLocations().map(copyLocation);
  } catch (error) {
    console.warn(`[PistonMotion] getAttachedBlocksLocations() failed: ${error}`);
    return [];
  }
}

function onPistonActivate(event) {
  try {
    const piston = event.piston;
    const pistonBlock = piston.block;
    const facingValue = pistonBlock.permutation.getState("facing_direction");
    const facing = typeof facingValue === "number"
      ? (FACING_NAMES[facingValue] ?? `unknown(${facingValue})`)
      : "unknown";

    const snapshot = {
      event: "piston_activate",
      tick: system.currentTick,
      dimension: pistonBlock.dimension.id,
      piston: {
        typeId: pistonBlock.typeId,
        location: copyLocation(pistonBlock.location),
        facing,
        facingValue
      },
      isExpanding: event.isExpanding,
      attachedBlocks: readAttachedBlocks(piston),
      attachedBlockLocations: readAttachedBlockLocations(piston)
    };

    console.warn(`[PistonMotion] ${JSON.stringify(snapshot)}`);
  } catch (error) {
    console.error(`[PistonMotion] Failed to inspect piston activation: ${error}`);
  }
}

world.afterEvents.pistonActivate.subscribe(onPistonActivate);
console.warn("[PistonMotion] Event probe loaded. Vanilla piston rendering is unchanged.");
