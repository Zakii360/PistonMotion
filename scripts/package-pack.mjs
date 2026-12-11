import { mkdir, readFile } from "node:fs/promises";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import path from "node:path";
import { fileURLToPath } from "node:url";

const run = promisify(execFile);
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const packDir = path.join(root, "behavior_pack");
const distDir = path.join(root, "dist");
const manifest = JSON.parse(await readFile(path.join(packDir, "manifest.json"), "utf8"));
const [major, minor, patch] = manifest.header.version;
const output = path.join(distDir, `PistonMotion-${major}.${minor}.${patch}.mcpack`);

await mkdir(distDir, { recursive: true });
if (process.platform === "win32") {
  const command = `Compress-Archive -Path '${packDir}\\*' -DestinationPath '${output}' -Force`;
  await run("powershell.exe", ["-NoProfile", "-Command", command]);
} else {
  await run("zip", ["-q", "-r", "-X", output, "."], { cwd: packDir });
}

console.log(`Created ${path.relative(root, output)}`);
