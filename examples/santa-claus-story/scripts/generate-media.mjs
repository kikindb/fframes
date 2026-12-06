import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import { resolve, join } from "node:path";

const project = resolve(import.meta.dirname, "..");
const media = join(project, "media");
const python = join(project, ".venv", "bin", "python");
const musicUrl = "https://assets.mixkit.co/music/533/533.mp3";

function run(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw new Error(command + " failed: " + result.stderr);
  if (result.stdout) process.stdout.write(result.stdout);
}

run(python, [join(project, "scripts", "generate-voice.py")]);

const scratch = await mkdtemp(join(tmpdir(), "santa-mixkit-"));
try {
  const response = await fetch(musicUrl);
  if (!response.ok) throw new Error("Mixkit download failed: " + response.status);
  const source = join(scratch, "santa-claus-is-here.mp3");
  await writeFile(source, Buffer.from(await response.arrayBuffer()));
  run("ffmpeg", [
    "-y", "-v", "error", "-i", source, "-t", "50",
    "-af", "afade=t=in:st=0:d=1.5,afade=t=out:st=47.5:d=2.5",
    "-codec:a", "libmp3lame", "-q:a", "2",
    join(media, "winter-lights.mp3"),
  ]);
} finally {
  await rm(scratch, { recursive: true, force: true });
}

console.log("Created a 50-second festive score with gentle fades.");
