"""Generate the Spanish Lord's Prayer narration and word-timed captions."""
import json
from pathlib import Path
import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.78
PAUSE_SECONDS = 1.35
SENTENCES = [
    "Vamos a rezar juntos, con calma y cariño.",
    "Padre nuestro, que estás en el cielo, santificado sea tu Nombre;",
    "venga a nosotros tu reino;",
    "hágase tu voluntad en la tierra como en el cielo.",
    "Danos hoy nuestro pan de cada día;",
    "perdona nuestras ofensas, como también nosotros perdonamos a los que nos ofenden;",
    "no nos dejes caer en la tentación, y líbranos del mal. Amén.",
    "Dale me gusta y suscríbete a Caeli Kids para más oraciones en familia.",
]
CTA_INDEX = len(SENTENCES) - 1

def caption_words(sentence: str, start: float, duration: float) -> list[dict]:
    tokens = sentence.split()
    weights = [max(2, len("".join(c for c in token if c.isalnum())) + (2 if token[-1:] in ".,:;!?" else 0)) for token in tokens]
    total = sum(weights)
    cursor = start
    words = []
    for token, weight in zip(tokens, weights):
        word_start = cursor
        cursor += max(0.2, duration - 0.1) * weight / total
        words.append({"text": token, "start": round(word_start, 3), "end": round(cursor, 3)})
    return words

def main() -> None:
    pipeline = KPipeline(lang_code="e", repo_id="hexgrad/Kokoro-82M")
    audio_parts, cues = [], []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)
    for index, sentence in enumerate(SENTENCES):
        speed = 1.0 if index == CTA_INDEX else SPEED
        audio = np.concatenate([chunk for _, _, chunk in pipeline(sentence, voice=VOICE, speed=speed)]).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append({"start": round(cursor, 3), "end": round(cursor + duration, 3), "words": caption_words(sentence, cursor, duration)})
        cursor += duration
        if index < CTA_INDEX:
            audio_parts.append(pause)
            cursor += len(pause) / SAMPLE_RATE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")
    if cursor > 46.5:
        raise SystemExit(f"Narration is too long ({cursor:.2f}s) for a 47-second video.")
    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    print(f"Narration: {cursor:.2f}s; Spanish Kokoro voice {VOICE} at {SPEED}x for the prayer.")

if __name__ == "__main__":
    main()
