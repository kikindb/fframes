"""Generate localized Apostles' Creed narration and word-timed captions."""
import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VERSIONS = {
    "es": {
        "lang": "e", "voice": "em_santa", "speed": 0.84, "pause": 0.5,
        "sentences": [
            "¿Qué creemos los cristianos? El Credo de los Apóstoles lo resume en una oración.",
            "Creemos en Dios, nuestro Padre, creador del cielo, de la tierra y de todo lo que vive.",
            "Creemos en Jesús, Hijo de Dios, que nació de María.",
            "Jesús nos enseñó a amar, ayudar y perdonar.",
            "Murió y fue sepultado.",
            "Al tercer día resucitó: volvió a vivir.",
            "Después subió al cielo.",
            "Creemos en el Espíritu Santo y en la Iglesia, la comunidad que sigue a Jesús.",
            "El Credo nos recuerda el perdón, la resurrección y la esperanza de vivir siempre junto a Dios.",
            "Al rezarlo, compartimos nuestra fe y recordamos que no estamos solos.",
            "Dale me gusta y suscríbete a Caeli Kids para aprender más sobre nuestra fe. ¡Hasta pronto!",
        ],
    },
    "en": {
        "lang": "a", "voice": "af_bella", "speed": 0.84, "pause": 0.5,
        "sentences": [
            "What do Christians believe? The Apostles' Creed sums it up in one prayer.",
            "We believe in God, our Father, who made the heavens, the earth, and every living thing.",
            "We believe in Jesus, God's Son, who was born to Mary.",
            "Jesus taught us to love, help, and forgive.",
            "He died and was buried.",
            "On the third day, he rose and came back to life.",
            "Then he went up to heaven.",
            "We believe in the Holy Spirit and the Church, the community that follows Jesus.",
            "The Creed reminds us of forgiveness, resurrection, and the hope of living with God forever.",
            "When we pray it, we share our faith and remember that we are not alone.",
            "Like and subscribe to Caeli Kids to learn more about our faith. See you soon!",
        ],
    },
}

def word_timings(sentence: str, start: float, duration: float) -> list[dict]:
    tokens = sentence.split()
    weights = [max(2, len("".join(c for c in token if c.isalnum())) + (2 if token[-1:] in ".,;:!?" else 0)) for token in tokens]
    total = sum(weights)
    cursor = start
    result = []
    for token, weight in zip(tokens, weights):
        word_start = cursor
        cursor += max(0.16, duration - 0.08) * weight / total
        result.append({"text": token, "start": round(word_start, 3), "end": round(cursor, 3)})
    return result

def main() -> None:
    media = PROJECT / "media"
    for locale, version in VERSIONS.items():
        pipeline = KPipeline(lang_code=version["lang"], repo_id="hexgrad/Kokoro-82M")
        audio_parts, cues = [], []
        cursor = 0.0
        pause = np.zeros(round(version["pause"] * SAMPLE_RATE), dtype=np.float32)
        for index, sentence in enumerate(version["sentences"]):
            chunks = [chunk for _, _, chunk in pipeline(sentence, voice=version["voice"], speed=version["speed"])]
            audio = np.concatenate(chunks).astype(np.float32, copy=False)
            duration = len(audio) / SAMPLE_RATE
            audio_parts.append(audio)
            cues.append({"start": round(cursor, 3), "end": round(cursor + duration, 3), "words": word_timings(sentence, cursor, duration)})
            cursor += duration
            if index < len(version["sentences"]) - 1:
                audio_parts.append(pause)
                cursor += version["pause"]
            print(f"{locale} {index + 1}/{len(version['sentences'])}: {duration:.2f}s")
        sf.write(media / f"narration-{locale}.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
        (media / f"captions-{locale}.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
        print(f"{locale}: speech plus pauses {cursor:.2f}s; Kokoro {version['voice']} at {version['speed']}x.")

if __name__ == "__main__":
    main()
