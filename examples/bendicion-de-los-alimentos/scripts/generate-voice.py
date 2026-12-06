"""Generate localized narration and word-timed captions with Kokoro."""
import json
from pathlib import Path
import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.88
PAUSE_SECONDS = 0.9
SENTENCES = ['Antes de comer, hagamos una pausa para dar gracias a Dios.', 'Jesús, bendice estos alimentos que vamos a compartir.', 'Gracias por las personas que los prepararon con cariño.', 'Gracias por la tierra, el agua y el sol que los ayudaron a crecer.', 'Gracias por nuestra familia y quienes están sentados a la mesa.', 'Cuida a quienes hoy no tienen suficiente comida.', 'Amén. Ahora disfrutemos y compartamos con mucho amor.', 'Dale me gusta y suscríbete a Caeli Kids para más momentos en familia.']
CTA_INDEX = len(SENTENCES) - 1

def caption_words(sentence: str, start: float, duration: float) -> list[dict]:
    tokens = sentence.split()
    weights = [max(2, len("".join(c for c in token if c.isalnum())) + (2 if token[-1:] in ".,;:!?" else 0)) for token in tokens]
    total = sum(weights)
    cursor = start
    words = []
    for token, weight in zip(tokens, weights):
        word_start = cursor
        cursor += max(0.18, duration - 0.08) * weight / total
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
    print(f"Narration: {cursor:.2f}s; Kokoro voice {VOICE} at {SPEED}x.")

if __name__ == "__main__":
    main()
