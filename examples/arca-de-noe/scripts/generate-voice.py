"""Generate Spanish Kokoro narration and word-timed captions."""

import json
import re
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
VOICE = "em_santa"
SPEED = 0.82
PAUSE_SECONDS = 0.36
POST_CTA_HOLD_SECONDS = 2.5
SENTENCES = [
    'Hace mucho tiempo, Noé escuchó a Dios y decidió construir un arca para cuidar a su familia y a los animales.',
    'Noé y su familia trabajaron juntos, colocando madera hasta que el gran barco estuvo listo.',
    'De dos en dos, los animales llegaron: elefantes, jirafas, leones y aves.',
    'Todos entraron al arca, y Noé cerró la puerta. Entonces comenzó a llover.',
    'La lluvia cayó muchos días. Dentro del arca, la familia compartía la comida y cuidaba a los animales.',
    'Cuando las aguas bajaron, Noé soltó una paloma para buscar tierra firme.',
    'La paloma regresó con una hoja verde. Después, el arca llegó a tierra y apareció un arcoíris.',
    'Noé y su familia dieron gracias. El arcoíris les recordó la promesa de Dios de cuidar su creación.',
    'Dale me gusta y suscríbete a Caeli Kids para ver más historias.',
]


def caption_words(sentence: str, start: float, chunks: list, pipeline: KPipeline) -> list[dict]:
    """Map Kokoro's predicted phoneme durations back to the spoken Spanish words."""
    words = []
    chunk_offsets = []
    offset = 0.0
    for chunk in chunks:
        chunk_offsets.append(offset)
        offset += len(chunk.audio) / SAMPLE_RATE

    chunk_index = 0
    phoneme_cursor = 0
    normalized_chunks = []
    for chunk in chunks:
        normalized = []
        source_indices = []
        for index, character in enumerate(chunk.phonemes):
            if character in "ˈˌ.,;:!?" or character.isspace():
                continue
            normalized.append({"β": "b", "m": "n", "ð": "d", "ɣ": "g", "ɡ": "g", "ŋ": "n"}.get(character, character))
            source_indices.append(index)
        normalized_chunks.append(("".join(normalized), source_indices))
    for token in re.findall(r"\S+", sentence):
        word = re.sub(r"^[^\w]+|[^\w]+$", "", token, flags=re.UNICODE)
        if not word:
            continue
        # Kokoro's Spanish pipeline uses EspeakG2P and returns one phoneme stream per chunk.
        # Search each word's phonemes in that stream, then use the model's per-phoneme durations.
        needle, _ = pipeline.g2p(word)
        needle = "".join(
            {"β": "b", "m": "n", "ð": "d", "ɣ": "g", "ɡ": "g", "ŋ": "n"}.get(character, character)
            for character in needle
            if character not in "ˈˌ.,;:!?" and not character.isspace()
        )
        while chunk_index < len(chunks):
            stream, source_indices = normalized_chunks[chunk_index]
            found = stream.find(needle, phoneme_cursor)
            if found >= 0:
                durations = chunks[chunk_index].pred_dur.tolist()
                source_start = source_indices[found]
                source_end = source_indices[found + len(needle) - 1] + 1
                word_start = sum(durations[: source_start + 1]) / 40.0
                word_end = sum(durations[: source_end + 1]) / 40.0
                words.append({
                    "text": token,
                    "start": round(start + chunk_offsets[chunk_index] + word_start, 3),
                    "end": round(start + chunk_offsets[chunk_index] + word_end, 3),
                })
                phoneme_cursor = found + len(needle)
                break
            chunk_index += 1
            phoneme_cursor = 0
        else:
            raise ValueError(f"Could not align the spoken word {token!r} to Kokoro phonemes")
    return words


def main() -> None:
    pipeline = KPipeline(lang_code="e", repo_id="hexgrad/Kokoro-82M")
    audio_parts, cues = [], []
    cursor = 0.0
    pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)
    for index, sentence in enumerate(SENTENCES):
        speed = 1.0 if index == len(SENTENCES) - 1 else SPEED
        chunks = list(pipeline(sentence, voice=VOICE, speed=speed))
        audio = np.concatenate([chunk.audio.detach().cpu().numpy() for chunk in chunks]).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        audio_parts.append(audio)
        cues.append({
            "start": round(cursor, 3),
            "end": round(cursor + duration, 3),
            "words": caption_words(sentence, cursor, chunks, pipeline),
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
    print(f"Narration: {cursor:.2f}s; Spanish Kokoro voice {VOICE} at {SPEED}x.")


if __name__ == "__main__":
    main()
