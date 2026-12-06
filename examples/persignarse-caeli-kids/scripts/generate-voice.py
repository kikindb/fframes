"""Generate Spanish and American English narration with word-timed captions."""
import json
from pathlib import Path
import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000

VERSIONS = {
    "es": {
        "lang": "e", "voice": "em_santa", "speed": 0.84, "pause": 1.3,
        "sentences": [
            "Hoy aprenderemos a persignarnos.",
            "Es un gesto sencillo para empezar a rezar.",
            "Con tu mano derecha, toca tu frente.",
            "Baja la mano hasta el pecho.",
            "Toca tu hombro izquierdo.",
            "Luego, el hombro derecho. Despacito.",
            "Junta las manos y di: Amén.",
            "Dios te acompaña y te ama.",
            "Dale me gusta y suscríbete a Caeli Kids.",
            "¡Nos vemos pronto!",
        ],
    },
    "en": {
        "lang": "a", "voice": "af_bella", "speed": 0.86, "pause": 0.9,
        "sentences": [
            "Today we will learn the sign of the cross.",
            "It is a simple way to begin a prayer.",
            "With your right hand, touch your forehead.",
            "Lower your hand to your chest.",
            "Touch your left shoulder.",
            "Then your right shoulder, nice and slowly.",
            "Bring your hands together and say: Amen.",
            "Remember, God is with you in love.",
            "Please like and subscribe to Caeli Kids.",
            "See you soon!",
        ],
    },
}

def word_timings(sentence: str, start: float, duration: float) -> list[dict]:
    words = sentence.split()
    weights = [max(2, len("".join(c for c in word if c.isalnum())) + (2 if word[-1:] in ".,;:!?" else 0)) for word in words]
    total = sum(weights)
    cursor = start
    out = []
    for word, weight in zip(words, weights):
        word_start = cursor
        cursor += max(0.2, duration - 0.08) * weight / total
        out.append({"text": word, "start": round(word_start, 3), "end": round(cursor, 3)})
    return out

def main() -> None:
    media = PROJECT / "media"
    for locale, version in VERSIONS.items():
        pipeline = KPipeline(lang_code=version["lang"], repo_id="hexgrad/Kokoro-82M")
        audio_parts, cues = [], []
        cursor = 0.0
        pause = np.zeros(round(version["pause"] * SAMPLE_RATE), dtype=np.float32)
        for index, sentence in enumerate(version["sentences"]):
            audio = np.concatenate([chunk for _, _, chunk in pipeline(sentence, voice=version["voice"], speed=version["speed"]) ]).astype(np.float32, copy=False)
            duration = len(audio) / SAMPLE_RATE
            audio_parts.append(audio)
            cues.append({"start": round(cursor, 3), "end": round(cursor + duration, 3), "words": word_timings(sentence, cursor, duration)})
            cursor += duration
            if index < len(version["sentences"]) - 1:
                audio_parts.append(pause)
                cursor += len(pause) / SAMPLE_RATE
        if cursor > 39.0:
            raise SystemExit(f"{locale} narration takes {cursor:.2f}s; the 47-second plan needs it under 39s for the closing card.")
        sf.write(media / f"narration-{locale}.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
        (media / f"captions-{locale}.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
        print(f"{locale}: {cursor:.2f}s using {version['voice']} at {version['speed']}x")

if __name__ == "__main__":
    main()
