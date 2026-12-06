"""Generate the Spanish bedtime prayer voice and word-timed captions with Kokoro."""
import json
from pathlib import Path
import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.78
PAUSE_SECONDS = 1.1
CTA_START_SECONDS = 34.0
SENTENCES = [
    "Cierra tus ojos y escucha esta oración con calma.",
    "Angelito de mi guarda, dulce compañía,",
    "no me desampares ni de noche ni de día.",
    "No me dejes solo, que me perdería.",
    "Hasta que me pongas en paz y alegría,",
    "con todos los santos, Jesús, José y María. Amén.",
    "Dale me gusta y suscríbete a Caeli Kids para más momentos de paz.",
]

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
        if index == len(SENTENCES) - 1 and cursor < CTA_START_SECONDS:
            gap = np.zeros(round((CTA_START_SECONDS - cursor) * SAMPLE_RATE), dtype=np.float32)
            audio_parts.append(gap)
            cursor += len(gap) / SAMPLE_RATE
        speed = 1.0 if index == len(SENTENCES) - 1 else SPEED
        audio = np.concatenate([chunk for _, _, chunk in pipeline(sentence, voice=VOICE, speed=speed)]).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append({"start": round(cursor, 3), "end": round(cursor + duration, 3), "words": caption_words(sentence, cursor, duration)})
        cursor += duration
        if index < len(SENTENCES) - 1:
            audio_parts.append(pause)
            cursor += len(pause) / SAMPLE_RATE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")
    if cursor > 39.5:
        raise SystemExit(f"Prayer narration is too long ({cursor:.2f}s) for a 40-second video.")
    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    print(f"Narration: {cursor:.2f}s; Spanish Kokoro voice {VOICE} at {SPEED}x before the closing invitation.")

if __name__ == "__main__":
    main()
