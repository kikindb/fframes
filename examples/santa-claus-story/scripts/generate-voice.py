"""Render Spanish story narration and word-level caption timings with Kokoro."""

import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline


PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.88
PAUSE_SECONDS = 0.55
CTA_START_SECONDS = 45.0
SENTENCES = [
    "Hace muchos siglos, en Mira, vivía Nicolás, famoso por su bondad.",
    "Cuenta la leyenda que ayudaba en secreto a quienes más lo necesitaban.",
    "Su historia llegó a los Países Bajos. Allí nació Sinterklaas.",
    "Luego cruzó el océano. Su nombre cambió: ahora era Santa Claus.",
    "Los cuentos lo llevaron al Polo Norte, a un taller lleno de juguetes.",
    "En Nochebuena, vuela en su trineo, guiado por sus renos.",
    "Mientras todos duermen, deja regalos junto al árbol.",
    "Pero su mayor regalo es compartir y pensar en los demás.",
    "Y cada Navidad, la magia vuelve a empezar.",
    "Dale me gusta y suscríbete a Caeli Kids para ver más historias.",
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
    pipeline = KPipeline(lang_code="e", repo_id="hexgrad/Kokoro-82M")
    audio_parts = []
    cues = []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)

    for index, sentence in enumerate(SENTENCES):
        if index == len(SENTENCES) - 1 and cursor < CTA_START_SECONDS:
            gap = np.zeros(round((CTA_START_SECONDS - cursor) * SAMPLE_RATE), dtype=np.float32)
            audio_parts.append(gap)
            cursor += len(gap) / SAMPLE_RATE
        chunks = [audio for _, _, audio in pipeline(sentence, voice=VOICE, speed=SPEED)]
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

    if cursor > 49.3:
        raise SystemExit(f"Narration is too long ({cursor:.2f}s) for a 50-second video.")

    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    print(f"Narration: {cursor:.2f}s; voice: Kokoro Spanish {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
