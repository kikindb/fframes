"""Render timed English voice segments with the free, local Kokoro model."""

from pathlib import Path
import soundfile as sf
import numpy as np
from kokoro import KPipeline
import json


PROJECT = Path(__file__).resolve().parents[1]
WORK = PROJECT / "work"
WORK.mkdir(exist_ok=True)
VOICE = "af_heart"
CTA_START_SECONDS = 45.0
SENTENCES = [
    "Long ago, Nicholas lived in Myra, known for his generous heart.",
    "Legend says he helped families in secret, leaving gifts when hope felt far away.",
    "His story crossed Europe. In the Netherlands, people called him Sinterklaas.",
    "Across the ocean, that name became Santa Claus, a Christmas legend of its own.",
    "Stories placed him at the North Pole, where a workshop brimmed with toys and letters.",
    "On Christmas Eve, he takes to the sky with reindeer leading his sleigh.",
    "While homes are sleeping, he leaves presents beneath the tree.",
    "The heart of the story has always been kindness: giving, sharing, and caring for others.",
    "And every Christmas, the wonder begins again.",
    "Please like this video and subscribe to Caeli Kids for more stories.",
]


def main():
    pipeline = KPipeline(lang_code="a")
    seconds = []
    cues = []
    rendered = []
    cursor = 0.0
    for index, sentence in enumerate(SENTENCES):
        if index == len(SENTENCES) - 1 and cursor < CTA_START_SECONDS:
            gap = np.zeros(round((CTA_START_SECONDS - cursor) * 24000), dtype=np.float32)
            rendered.append(gap)
            cursor += len(gap) / 24000
        chunks = [audio for _, _, audio in pipeline(sentence, voice=VOICE, speed=1.05)]
        audio = np.concatenate(chunks)
        duration = len(audio) / 24000
        seconds.append(duration)
        rendered.append(audio)
        tokens = sentence.split()
        weights = [max(2, len("".join(ch for ch in token if ch.isalnum())) + (2 if token[-1:] in ".,:;!?" else 0)) for token in tokens]
        total_weight = sum(weights)
        word_cursor = cursor
        words = []
        for token, weight in zip(tokens, weights):
            word_start = word_cursor
            word_cursor += max(0.25, duration - 0.08) * weight / total_weight
            words.append({"text": token, "start": round(word_start, 3), "end": round(word_cursor, 3)})
        cues.append({"start": round(cursor, 3), "end": round(cursor + duration, 3), "words": words})
        cursor += duration
        if index < len(SENTENCES) - 1:
            pause = np.zeros(int(0.18 * 24000), dtype=np.float32)
            rendered.append(pause)
            cursor += len(pause) / 24000
        print(f"{index + 1}/{len(SENTENCES)}: {seconds[-1]:.2f}s")

    if cursor > 49.8:
        raise SystemExit(f"Narration is too long ({cursor:.2f}s) for a 50-second video.")
    sf.write(PROJECT / "media" / "narration.wav", np.concatenate(rendered), 24000, subtype="PCM_16")
    (PROJECT / "media" / "story-captions.json").write_text(json.dumps({"cues": cues}, indent=2) + "\n")
    for part in WORK.glob("voice-*.wav"):
        part.unlink()
    print(f"Total narration: {cursor:.2f}s; voice: Kokoro {VOICE} (American English).")


if __name__ == "__main__":
    main()
