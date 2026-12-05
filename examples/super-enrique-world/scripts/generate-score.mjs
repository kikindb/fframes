import { writeFile } from "node:fs/promises";

// The Workshop melody and bass pattern are adapted from the supplied game's
// src/game/audio.ts and rendered offline so the film's sound stays frame-locked.
const melody = [
  76, 0, 79, 81, 79, 76, 74, 0, 72, 0, 76, 79, 81, 79, 76, 0,
  77, 0, 81, 84, 81, 77, 76, 0, 74, 0, 77, 79, 76, 74, 72, 0,
  84, 0, 83, 79, 81, 0, 76, 0, 77, 81, 84, 0, 86, 84, 81, 0,
  79, 0, 76, 79, 83, 0, 81, 79, 77, 0, 74, 77, 79, 76, 74, 0,
  72, 0, 76, 0, 79, 81, 84, 76, 77, 0, 81, 84, 88, 84, 81, 0,
  83, 0, 79, 0, 76, 79, 83, 0, 86, 0, 83, 81, 79, 77, 74, 0,
  76, 0, 79, 84, 81, 79, 76, 0, 72, 76, 79, 81, 84, 81, 79, 0,
  77, 81, 84, 0, 81, 77, 76, 74, 72, 0, 76, 0, 72, 0, 0, 0,
];
const bass = [48, 45, 53, 55, 45, 53, 52, 55, 48, 53, 52, 55, 48, 45, 53, 48];
const sampleRate = 22_050;
const seconds = 30;
const interval = 30 / 112;
const samples = new Float32Array(sampleRate * seconds);

function note(pitch, start, duration, volume, shape = "triangle") {
  const frequency = 440 * 2 ** ((pitch - 69) / 12);
  const first = Math.max(0, Math.floor(start * sampleRate));
  const last = Math.min(samples.length, Math.ceil((start + duration) * sampleRate));
  for (let i = first; i < last; i += 1) {
    const t = i / sampleRate - start;
    const phase = 2 * Math.PI * frequency * t;
    const wave = shape === "sine" ? Math.sin(phase) : (2 / Math.PI) * Math.asin(Math.sin(phase));
    const attack = Math.min(1, t / 0.012);
    const release = Math.min(1, (duration - t) / 0.045);
    samples[i] += wave * volume * attack * release;
  }
}

for (let step = 0, start = 0; start < seconds; step += 1, start += interval) {
  const pitch = melody[step % melody.length];
  const root = bass[Math.floor(step / 8) % bass.length];
  if (pitch) note(pitch, start, interval * 0.82, 0.11);
  if (step % 4 === 0) note(root, start, interval * 1.7, 0.13, "sine");
  if (step % 4 === 2) note(root + 19, start, interval * 0.62, 0.045);
  if (step % 2 === 0) note(step % 4 === 0 ? 38 : 51, start, 0.075, 0.05, "sine");
}

const dataSize = samples.length * 2;
const wav = Buffer.alloc(44 + dataSize);
wav.write("RIFF", 0);
wav.writeUInt32LE(36 + dataSize, 4);
wav.write("WAVE", 8);
wav.write("fmt ", 12);
wav.writeUInt32LE(16, 16);
wav.writeUInt16LE(1, 20);
wav.writeUInt16LE(1, 22);
wav.writeUInt32LE(sampleRate, 24);
wav.writeUInt32LE(sampleRate * 2, 28);
wav.writeUInt16LE(2, 32);
wav.writeUInt16LE(16, 34);
wav.write("data", 36);
wav.writeUInt32LE(dataSize, 40);

for (let i = 0; i < samples.length; i += 1) {
  const fade = Math.min(1, (seconds - i / sampleRate) / 1.6);
  const limited = Math.tanh(samples[i] * 1.35) * fade;
  wav.writeInt16LE(Math.round(Math.max(-1, Math.min(1, limited)) * 32767), 44 + i * 2);
}

await writeFile(new URL("../media/night-signal.wav", import.meta.url), wav);
console.log(`Wrote ${seconds}s mono score at ${sampleRate} Hz`);
