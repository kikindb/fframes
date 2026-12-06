"""Render Spanish nativity narration and word-level caption timings with Kokoro."""

import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline


PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.8
PAUSE_SECONDS = 0.42
CTA_START_SECONDS = 60.0
SENTENCES = [
    "Hace muchos siglos, tres sabios de Oriente observaban el cielo nocturno.",
    "Una estrella nueva brilló con fuerza y despertó su asombro.",
    "Convencidos de que anunciaba un gran nacimiento, emprendieron el camino.",
    "Atravesaron tierras y desiertos, siguiendo aquella luz resplandeciente.",
    "En Jerusalén preguntaron dónde había nacido el rey de los judíos.",
    "Jesús ya había nacido en Belén; allí encontraron a María con el niño.",
    "Se postraron para adorarlo y le ofrecieron oro, incienso y mirra.",
    "Advertidos en sueños, regresaron a su tierra por otro camino.",
    "El Evangelio no dice cuántos eran; la tradición los recuerda como tres por sus regalos.",
    "Su historia anuncia esperanza para el mundo.",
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
        speed = 1.0 if index == len(SENTENCES) - 1 else SPEED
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

    if cursor > 64.5:
        raise SystemExit(f"Narration is too long ({cursor:.2f}s) for a 65-second video.")

    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    print(f"Narration: {cursor:.2f}s; voice: Kokoro Spanish {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
