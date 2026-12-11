import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const manifestPath = new URL("../behavior_pack/manifest.json", import.meta.url);
const scriptPath = new URL("../behavior_pack/scripts/main.js", import.meta.url);
const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
const source = await readFile(scriptPath, "utf8");

assert.equal(manifest.format_version, 2, "manifest format_version must be 2");
assert.match(manifest.header.uuid, /^[0-9a-f-]{36}$/i, "header UUID must be valid");
assert.equal(manifest.modules.length, 1, "expected exactly one script module");
assert.equal(manifest.modules[0].type, "script");
assert.equal(manifest.modules[0].language, "javascript");
assert.equal(manifest.modules[0].entry, "scripts/main.js");
assert.match(manifest.modules[0].uuid, /^[0-9a-f-]{36}$/i, "module UUID must be valid");
assert.notEqual(manifest.header.uuid, manifest.modules[0].uuid, "header and module UUIDs must differ");
assert.ok(
  manifest.dependencies.some((dependency) =>
    dependency.module_name === "@minecraft/server" && dependency.version === "2.12.0"
  ),
  "expected stable @minecraft/server 2.12.0 dependency"
);

for (const token of [
  "world.afterEvents.pistonActivate.subscribe",
  "event.piston",
  "event.isExpanding",
  "getAttachedBlocks()",
  "getAttachedBlocksLocations()"
]) {
  assert.ok(source.includes(token), `missing required API usage: ${token}`);
}

console.log("Pack structure and piston-event API checks passed.");
