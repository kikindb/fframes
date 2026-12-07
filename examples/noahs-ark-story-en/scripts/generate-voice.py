"""Generate American English Kokoro narration and word-timed captions."""

import json
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "af_bella"
SPEED = 0.92
PAUSE_SECONDS = 0.36
POST_CTA_HOLD_SECONDS = 2.5
SENTENCES = [
    'Long ago, Noah listened to God and began building a big boat to keep his family and the animals safe.',
    'Noah and his family worked together, laying each board until the ark was ready.',
    'Animals came in pairs: elephants, giraffes, lions, and birds.',
    'Everyone went inside, and Noah closed the door. Then rain began to fall.',
    'It rained for many days. Inside, the family shared food and cared for the animals.',
    'When the waters began to fall, Noah sent a dove to look for dry land.',
    'The dove returned with a fresh green leaf. Soon the ark rested on land, and a rainbow appeared.',
    "Noah and his family gave thanks. The rainbow reminded them of God's promise to care for creation.",
    'Please like and subscribe to Caeli Kids for more stories.',
]


def caption_words(start: float, chunks: list) -> list[dict]:
    """Use Kokoro's predicted phoneme alignment for each English token."""
    result = []
    chunk_offset = 0.0
    for chunk in chunks:
        for token in chunk.tokens or []:
            if any(character.isalnum() for character in token.text):
                result.append({
                    "text": token.text,
                    "start": round(start + chunk_offset + token.start_ts, 3),
                    "end": round(start + chunk_offset + token.end_ts, 3),
                })
            elif result:
                result[-1]["text"] += token.text
        chunk_offset += len(chunk.audio) / SAMPLE_RATE
    return result


def main() -> None:
    pipeline = KPipeline(lang_code="a", repo_id="hexgrad/Kokoro-82M")
    audio_parts, cues = [], []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)
    for index, sentence in enumerate(SENTENCES):
        speed = 1.05 if index == len(SENTENCES) - 1 else SPEED
        chunks = list(pipeline(sentence, voice=VOICE, speed=speed))
        audio = np.concatenate([chunk.audio.detach().cpu().numpy() for chunk in chunks]).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append({
            "start": round(cursor, 3),
            "end": round(cursor + duration, 3),
            "words": caption_words(cursor, chunks),
        })
        cursor += duration
        if index < len(SENTENCES) - 1:
            audio_parts.append(pause)
            cursor += len(pause) / SAMPLE_RATE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")

    hold = np.zeros(round(POST_CTA_HOLD_SECONDS * SAMPLE_RATE), dtype=np.float32)
    audio_parts.append(hold)
    cursor += len(hold) / SAMPLE_RATE

    media = PROJECT / "media"
    sf.write(media / "narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (media / "story-captions.json").write_text(
        json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n"
    )
    print(f"Narration: {cursor:.2f}s; American English Kokoro voice {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
