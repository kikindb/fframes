"""Render English narration and word-level caption timings with Kokoro."""

import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline


PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "af_bella"
SPEED = 0.92
PAUSE_SECONDS = 0.42
CTA_START_SECONDS = 60.0
SENTENCES = [
    "Long ago, wise travelers from the East studied the night sky.",
    "Then a new star appeared, shining brighter than all the others.",
    "They believed it announced the birth of a great king, so they set out.",
    "Across mountains and desert, they followed its light.",
    "In Jerusalem, they asked King Herod, where is the child born to be king?",
    "Jesus had been born in Bethlehem. There they found Mary with her child.",
    "They knelt to honor him and offered three gifts: gold, frankincense, and myrrh.",
    "That night, a dream warned them not to return to Herod.",
    "So they went home by another road.",
    "Matthew never says how many Magi came.",
    "Later tradition remembers three, one for each gift.",
    "Their journey still points to hope for the world.",
    "Please like this video and subscribe to Caeli Kids for more stories.",
]


def caption_words(sentence: str, start: float, duration: float) -> list[dict]:
    tokens = sentence.split()
    weights = [
        max(2, len("".join(char for char in token if char.isalnum())) + (2 if token[-1:] in ".,:;!?" else 0))
        for token in tokens
    ]
    total = sum(weights)
    spoken_duration = max(0.2, duration - 0.1)
    cursor = start
    words = []
    for token, weight in zip(tokens, weights):
        word_start = cursor
        cursor += spoken_duration * weight / total
        words.append({"text": token, "start": round(word_start, 3), "end": round(cursor, 3)})
    return words


def main() -> None:
    pipeline = KPipeline(lang_code="a", repo_id="hexgrad/Kokoro-82M")
    audio_parts = []
    cues = []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)

    for index, sentence in enumerate(SENTENCES):
        if index == len(SENTENCES) - 1 and cursor < CTA_START_SECONDS:
            gap = np.zeros(round((CTA_START_SECONDS - cursor) * SAMPLE_RATE), dtype=np.float32)
            audio_parts.append(gap)
            cursor += len(gap) / SAMPLE_RATE
        speed = 1.1 if index == len(SENTENCES) - 1 else SPEED
        chunks = [audio for _, _, audio in pipeline(sentence, voice=VOICE, speed=speed)]
        audio = np.concatenate(chunks).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append({
            "start": round(cursor, 3),
            "end": round(cursor + duration, 3),
            "words": caption_words(sentence, cursor, duration),
        })
        cursor += duration
        if index < len(SENTENCES) - 1:
            audio_parts.append(pause)
            cursor += len(pause) / SAMPLE_RATE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")

    if cursor > 64.9:
        raise SystemExit(f"Narration is too long ({cursor:.2f}s) for a 65-second video.")

    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    print(f"Narration: {cursor:.2f}s; voice: Kokoro American English {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
