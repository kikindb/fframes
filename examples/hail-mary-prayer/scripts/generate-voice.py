"""Generate the American English Hail Mary narration and word-timed captions."""

import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "af_bella"
SPEED = 0.82
PAUSE_SECONDS = 1.1
SENTENCES = [
    "Today we'll learn a well-loved prayer called the Hail Mary.",
    "It is a way to greet Mary and ask her to pray with us.",
    "Let's say it slowly together.",
    "Hail Mary, full of grace. The Lord is with you.",
    "Blessed are you among women, and blessed is the fruit of your womb, Jesus.",
    "Holy Mary, Mother of God, pray for us sinners, now and at the hour of our death. Amen.",
    "May Mary's love stay with your family. Please like this video and subscribe to Caeli Kids so we can pray together again.",
]
CTA_INDEX = len(SENTENCES) - 1


def caption_words(sentence: str, start: float, duration: float) -> list[dict]:
    tokens = sentence.split()
    weights = [
        max(2, len("".join(c for c in token if c.isalnum())) + (2 if token[-1:] in ".,:;!?" else 0))
        for token in tokens
    ]
    total = sum(weights)
    cursor = start
    words = []
    for token, weight in zip(tokens, weights):
        word_start = cursor
        cursor += max(0.2, duration - 0.1) * weight / total
        words.append({"text": token, "start": round(word_start, 3), "end": round(cursor, 3)})
    return words


def main() -> None:
    pipeline = KPipeline(lang_code="a", repo_id="hexgrad/Kokoro-82M")
    audio_parts, cues = [], []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)
    for index, sentence in enumerate(SENTENCES):
        speed = 1.0 if index == CTA_INDEX else SPEED
        audio = np.concatenate(
            [chunk for _, _, chunk in pipeline(sentence, voice=VOICE, speed=speed)]
        ).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append(
            {
                "start": round(cursor, 3),
                "end": round(cursor + duration, 3),
                "words": caption_words(sentence, cursor, duration),
            }
        )
        cursor += duration
        if index < CTA_INDEX:
            audio_parts.append(pause)
            cursor += len(pause) / SAMPLE_RATE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")

    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(
        json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n"
    )
    print(f"Narration: {cursor:.2f}s; American English Kokoro voice {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
