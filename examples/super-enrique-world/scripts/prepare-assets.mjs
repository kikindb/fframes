import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import { resolve, join } from "node:path";

const project = resolve(import.meta.dirname, "..");
const mediaAtlas = join(project, "media", "atlas_game.png");
const atlasUrl = "https://raw.githubusercontent.com/giruagent/super-enrique-world/main/public/character/atlas_game.webp";

function run(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw new Error(command + " failed: " + result.stderr);
}

const scratch = await mkdtemp(join(tmpdir(), "super-enrique-assets-"));
try {
  const response = await fetch(atlasUrl);
  if (!response.ok) throw new Error("Game atlas download failed: " + response.status);
  const source = join(scratch, "atlas_game.webp");
  await writeFile(source, Buffer.from(await response.arrayBuffer()));
  run("ffmpeg", ["-y", "-v", "error", "-i", source, "-frames:v", "1", mediaAtlas]);
} finally {
  await rm(scratch, { recursive: true, force: true });
}

console.log("Prepared the game atlas locally for rendering.");
