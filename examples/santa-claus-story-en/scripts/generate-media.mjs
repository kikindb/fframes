import { mkdir, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { spawnSync } from "node:child_process";

const project = resolve(import.meta.dirname, "..");
const media = join(project, "media");
await mkdir(media, { recursive: true });

const voice = spawnSync(join(project, ".venv/bin/python"), [join(project, "scripts/generate-voice.py")], {
  cwd: project,
  encoding: "utf8",
  env: { ...process.env, HF_HOME: join(project, ".model-cache") },
});
if (voice.status !== 0) throw new Error(voice.stderr || "Kokoro voice generation failed");
process.stdout.write(voice.stdout);

const sampleRate = 48000;
const duration = 45;
const samples = new Float32Array(sampleRate * duration);
const chordProgression = [
  [50, 54, 57, 62], // D major
  [45, 52, 57, 61], // A major
  [47, 50, 54, 59], // B minor
  [43, 50, 55, 59], // G major
];
const melody = [86, 83, 81, 78, 79, 83, 86, 90, 88, 86, 83, 81, 79, 78, 74, 78];

function midiHz(note) {
  return 440 * 2 ** ((note - 69) / 12);
}

function addTone(note, start, length, volume, style) {
  const frequency = midiHz(note);
  const first = Math.max(0, Math.floor(start * sampleRate));
  const last = Math.min(samples.length, Math.ceil((start + length) * sampleRate));
  for (let index = first; index < last; index += 1) {
    const t = index / sampleRate - start;
    const attack = Math.min(1, t / (style === "pad" ? 0.36 : 0.012));
    const release = Math.min(1, (length - t) / (style === "pad" ? 0.7 : 0.48));
    const envelope = style === "bell" ? attack * Math.exp(-t * 2.5) : attack * release;
    const overtone = style === "bell" ? 0.34 * Math.sin(2 * Math.PI * frequency * 2.72 * t) : 0.12 * Math.sin(2 * Math.PI * frequency * 2 * t);
    const third = style === "bell" ? 0.12 * Math.sin(2 * Math.PI * frequency * 4.16 * t) : 0;
    samples[index] += (Math.sin(2 * Math.PI * frequency * t) + overtone + third) * volume * envelope;
  }
}

const bar = 3.2;
for (let barIndex = 0; barIndex * bar < duration; barIndex += 1) {
  for (const pitch of chordProgression[barIndex % chordProgression.length]) {
    addTone(pitch, barIndex * bar, bar * 1.35, pitch < 55 ? 0.025 : 0.017, "pad");
  }
}
for (let step = 0, start = 0; start < duration; step += 1, start += 0.8) {
  const pitch = melody[step % melody.length];
  if (step % 2 === 0) addTone(pitch, start, 1.05, 0.035, "bell");
  if (step % 8 === 6) addTone(pitch + 12, start + 0.22, 0.68, 0.018, "bell");
}

const pcm = Buffer.alloc(44 + samples.length * 2);
pcm.write("RIFF", 0);
pcm.writeUInt32LE(36 + samples.length * 2, 4);
pcm.write("WAVE", 8);
pcm.write("fmt ", 12);
pcm.writeUInt32LE(16, 16);
pcm.writeUInt16LE(1, 20);
pcm.writeUInt16LE(1, 22);
pcm.writeUInt32LE(sampleRate, 24);
pcm.writeUInt32LE(sampleRate * 2, 28);
pcm.writeUInt16LE(2, 32);
pcm.writeUInt16LE(16, 34);
pcm.write("data", 36);
pcm.writeUInt32LE(samples.length * 2, 40);
for (let index = 0; index < samples.length; index += 1) {
  const fade = Math.min(1, (duration - index / sampleRate) / 2);
  const limited = Math.tanh(samples[index] * 1.5 * fade);
  pcm.writeInt16LE(Math.round(Math.max(-1, Math.min(1, limited)) * 32767), 44 + index * 2);
}
await writeFile(join(media, "winter-story.wav"), pcm);
console.log(`Wrote ${duration}s original winter score at ${sampleRate} Hz.`);
