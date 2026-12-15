"""Synthesize an original instrumental arrangement of the traditional Posadas melody.

Melody reference: 'Para Pedir Posadas', pp. 6–7 of How to Celebrate a
Mexican Posada (Hugo Olaiz). No recording or accompaniment is sampled.
"""
from pathlib import Path
import math
import subprocess
import wave
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RATE = 44100
BEAT = 60 / 104
rng = np.random.default_rng(2718)
# Each bar is in 3/4. Durations are in quarter-note beats.
melody = [
    [(69,1),(66,1),(62,1)], [(62,1),(64,1),(66,1)],
    [(64,1),(67,.5),(66,.5),(67,.5),(69,.5)], [(67,2),(None,1)],
    [(67,1),(64,1),(61,1)], [(61,1),(64,1),(67,1)],
    [(66,1),(69,.5),(68,.5),(69,.5),(71,.5)], [(69,2),(None,1)],
    [(72,1),(69,1),(66,1)], [(62,2),(62,1)],
    [(71,1.5),(70,.5),(71,.5),(69,.5)], [(71,2),(None,1)],
    [(74,1),(73,1),(71,1)], [(69,1),(71,1),(67,1)],
    [(66,1),(69,.5),(68,.5),(71,.5),(69,.5)],
    [(64,1),(67,.5),(66,.5),(69,.5),(67,.5)], [(66,2),(None,1)],
]
chords = ["D","D","A7","A7","A7","A7","D","D",
          "D7","D","G","G","G","D","D","A7","D"]
voicings = {"D":(38,54,57,62,66), "A7":(33,55,61,64,69),
            "D7":(38,54,57,60,66), "G":(43,55,59,62,67)}

def pluck(note, seconds, kind):
    n = max(1, int(seconds * RATE))
    t = np.arange(n) / RATE
    freq = 440 * 2 ** ((note - 69) / 12)
    if kind == "guitar":
        # A lightly damped plucked string, with a short pick transient.
        period = max(2, round(RATE / freq))
        buf = rng.uniform(-1, 1, period)
        out = np.empty(n)
        for i in range(n):
            j = i % period
            out[i] = buf[j]
            buf[j] = .497 * (buf[j] + buf[(j+1) % period])
        out *= np.exp(-2.0*t)
    elif kind == "bell":
        out = (np.sin(2*np.pi*freq*t) + .24*np.sin(2*np.pi*freq*2.01*t)
               + .11*np.sin(2*np.pi*freq*3.98*t)) * np.exp(-3.8*t)
    else:
        out = (np.sin(2*np.pi*freq*t) + .32*np.sin(4*np.pi*freq*t)
               + .10*np.sin(6*np.pi*freq*t)) * np.exp(-2.2*t)
    attack = np.minimum(1, t / (.008 if kind == "guitar" else .014))
    release = np.minimum(1, np.maximum(0, (seconds-t)/.09))
    return out * attack * release

bars = len(melody)*3 + 2
length = bars*3*BEAT + 2
mix = np.zeros((int(length*RATE), 2))
def add(beat, note, dur, kind, amp, pan):
    if note is None:
        return
    start = int(max(0, beat*BEAT)*RATE)
    sig = pluck(note, dur*BEAT+.12, kind) * amp
    n = min(len(sig), len(mix)-start)
    if n <= 0:
        return
    mix[start:start+n,0] += sig[:n] * math.sqrt((1-pan)/2)
    mix[start:start+n,1] += sig[:n] * math.sqrt((1+pan)/2)

for bar in range(bars):
    if bar < 2:
        chord = "D" if bar == 0 else "A7"
    else:
        chord = chords[(bar-2) % len(chords)]
    bass, *upper = voicings[chord]
    b = bar*3
    add(b, bass, 1.25, "bass", .19, -.15)
    for beat in (1, 2):
        for k, note in enumerate(upper[1:]):
            add(b+beat+k*.018, note, .78, "guitar", .046, -.45+k*.12)
    if bar >= 2:
        pos = float(b)
        for note, dur in melody[(bar-2) % len(melody)]:
            add(pos, note, dur*.90, "guitar", .15, .20)
            if bar >= 2+len(melody) and note is not None and note >= 67 and dur >= 1:
                add(pos+.025, note+12, dur*.72, "bell", .022, .45)
            pos += dur

# A quiet stereo room made from synthetic early reflections.
for delay, gain, cross in ((.037,.13,True),(.071,.09,False),(.113,.065,True),(.173,.035,False)):
    shift = int(delay*RATE)
    source = mix[:-shift, ::-1] if cross else mix[:-shift]
    mix[shift:] += source * gain
peak = np.max(np.abs(mix))
mix *= .75 / max(peak, 1e-9)
fade = int(RATE*.8)
mix[:fade] *= np.linspace(0,1,fade)[:,None]
mix[-fade:] *= np.linspace(1,0,fade)[:,None]
path = ROOT / "production" / "posadas-arrangement.wav"
path.parent.mkdir(exist_ok=True)
with wave.open(str(path), "wb") as output:
    output.setparams((2,2,RATE,0,"NONE","not compressed"))
    output.writeframes((np.clip(mix,-1,1)*32767).astype("<i2").tobytes())
subprocess.run(["ffmpeg","-loglevel","error","-y","-i",str(path),"-c:a","libmp3lame",
                "-b:a","192k",str(ROOT/"media"/"camino-a-la-posada.mp3")],check=True)
