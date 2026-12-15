"""Generate localized Kokoro narration and phoneme-timed karaoke captions."""

import json
import re
import subprocess
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
PAUSE_SECONDS = 0.32
ENDING_HOLD_SECONDS = 0.55
VERSIONS = {
    "es": {"lang": "e", "voice": "em_santa", "speed": 0.92, "sentences": [
        "¿Por qué María y José tocaban tantas puertas?",
        "Viajaban a Belén, bajo un cielo lleno de estrellas.",
        "María esperaba a Jesús y necesitaba un lugar para descansar.",
        "La Biblia cuenta que Jesús nació en Belén. Las Posadas es una tradición posterior que recuerda ese viaje.",
        "En México, del dieciséis al veinticuatro de diciembre, las familias caminan juntas con farolitos.",
        "Son nueve noches de preparación para Navidad. Cada luz recuerda el camino de María y José.",
        "Afuera de una casa, cantan para pedir posada, un lugar donde quedarse.",
        "Desde adentro, otra familia responde cantando. Así se turnan las voces.",
        "¡Y por fin se abre la puerta! Una luz cálida los recibe.",
        "Todos comparten ponche y fruta junto a una piñata de estrella de siete picos.",
        "Un adulto sirve el ponche caliente en una taza de barro.",
        "Un niño ve a alguien afuera y le sonríe. Le hace un lugar a su lado.",
        "Así nos preparamos con alegría para celebrar el nacimiento de Jesús.",
        "En muchas casas, las familias rezan juntas junto al nacimiento.",
        "Porque cuando abrimos nuestro corazón a los demás, también le hacemos un lugar a Jesús.",
    ]},
    "en": {"lang": "a", "voice": "af_bella", "speed": 0.96, "sentences": [
        "Why were Mary and Joseph knocking on doors?",
        "They traveled toward Bethlehem under a sky full of stars.",
        "Mary was expecting Jesus and needed a place to rest.",
        "The Bible tells us Jesus was born in Bethlehem. Las Posadas is a later tradition that remembers that journey.",
        "In Mexico, families carry little lanterns together from December sixteenth through Christmas Eve.",
        "The nine nights help families prepare for Christmas. Each light recalls the journey.",
        "Outside a home, they sing to ask for posada, a place to stay.",
        "The family inside sings back. The two groups take turns.",
        "At last, the door opens! Warm light welcomes everyone in.",
        "They share fruit and warm ponche beside a colorful, seven-pointed star piñata.",
        "An adult pours the warm fruit drink into a little clay cup.",
        "A child spots someone outside and smiles. They make room beside them.",
        "This is how families joyfully prepare to celebrate the birth of Jesus.",
        "In many homes, families pray together beside the Nativity scene.",
        "When we welcome someone with love, we make room for Jesus, too.",
    ]},
}


def english_words(start: float, chunks: list) -> list[dict]:
    result = []
    chunk_offset = 0.0
    for chunk in chunks:
        for token in chunk.tokens or []:
            if any(character.isalnum() for character in token.text):
                result.append({"text": token.text, "start": round(start + chunk_offset + token.start_ts, 3), "end": round(start + chunk_offset + token.end_ts, 3)})
            elif result:
                result[-1]["text"] += token.text
        chunk_offset += len(chunk.audio) / SAMPLE_RATE
    return result


def spanish_words(sentence: str, start: float, chunks: list, pipeline: KPipeline) -> list[dict]:
    result = []
    chunk_offsets, offset = [], 0.0
    for chunk in chunks:
        chunk_offsets.append(offset)
        offset += len(chunk.audio) / SAMPLE_RATE
    normalized_chunks = []
    for chunk in chunks:
        chars, source_indices = [], []
        for index, char in enumerate(chunk.phonemes):
            if char in "ˈˌ.,;:!?" or char.isspace():
                continue
            chars.append({"β": "b", "m": "n", "ð": "d", "ɣ": "g", "ɡ": "g", "ŋ": "n", "ɛ": "e"}.get(char, char))
            source_indices.append(index)
        normalized_chunks.append(("".join(chars), source_indices))

    chunk_index = phoneme_cursor = 0
    for token in re.findall(r"\S+", sentence):
        word = re.sub(r"^[^\w]+|[^\w]+$", "", token, flags=re.UNICODE)
        if not word:
            continue
        phonemes, _ = pipeline.g2p(word)
        needle = "".join({"β": "b", "m": "n", "ð": "d", "ɣ": "g", "ɡ": "g", "ŋ": "n", "ɛ": "e"}.get(char, char) for char in phonemes if char not in "ˈˌ.,;:!?" and not char.isspace())
        while chunk_index < len(chunks):
            stream, source_indices = normalized_chunks[chunk_index]
            found = stream.find(needle, phoneme_cursor)
            if found >= 0:
                durations = chunks[chunk_index].pred_dur.tolist()
                source_start, source_end = source_indices[found], source_indices[found + len(needle) - 1] + 1
                word_start = sum(durations[: source_start + 1]) / 40.0
                word_end = sum(durations[: source_end + 1]) / 40.0
                result.append({"text": token, "start": round(start + chunk_offsets[chunk_index] + word_start, 3), "end": round(start + chunk_offsets[chunk_index] + word_end, 3)})
                phoneme_cursor = found + len(needle)
                break
            chunk_index += 1
            phoneme_cursor = 0
        else:
            raise ValueError(f"Could not align spoken Spanish word {token!r} to Kokoro phonemes")
    return result


def main() -> None:
    media = PROJECT / "media"
    scene_starts_by_language = {}
    durations = {}
    for locale, version in VERSIONS.items():
        pipeline = KPipeline(lang_code=version["lang"], repo_id="hexgrad/Kokoro-82M")
        audio_parts, cues, scene_starts = [], [], []
        cursor = 0.0
        pause = np.zeros(round(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32)
        for index, sentence in enumerate(version["sentences"]):
            scene_starts.append(round(cursor, 3))
            chunks = list(pipeline(sentence, voice=version["voice"], speed=version["speed"]))
            audio = np.concatenate([chunk.audio.detach().cpu().numpy() for chunk in chunks]).astype(np.float32, copy=False)
            duration = len(audio) / SAMPLE_RATE
            words = spanish_words(sentence, cursor, chunks, pipeline) if locale == "es" else english_words(cursor, chunks)
            # Keep each displayed block short enough to fit a 1080px portrait caption panel.
            for word_index in range(0, len(words), 6):
                group = words[word_index:word_index + 6]
                cues.append({"start": group[0]["start"], "end": group[-1]["end"], "words": group})
            audio_parts.append(audio)
            cursor += duration
            if index < len(version["sentences"]) - 1:
                audio_parts.append(pause)
                cursor += len(pause) / SAMPLE_RATE
            print(f"{locale} {index + 1}/{len(version['sentences'])}: {duration:.2f}s")
        narration_end = cursor
        audio_parts.append(np.zeros(round(ENDING_HOLD_SECONDS * SAMPLE_RATE), dtype=np.float32))
        cursor += ENDING_HOLD_SECONDS
        sf.write(media / f"narration-{locale}.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
        (media / f"captions-{locale}.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
        scene_starts_by_language[locale] = scene_starts
        durations[locale] = cursor
        print(f"{locale}: spoken narration {narration_end:.2f}s; ending hold {ENDING_HOLD_SECONDS:.1f}s; runtime {cursor:.2f}s")

    for locale, starts in scene_starts_by_language.items():
        values = ", ".join(f"{value:.3f}" for value in starts)
        words = json.loads((media / f"captions-{locale}.json").read_text())["cues"]
        flat_words = [word for cue in words for word in cue["words"]]
        normalized = lambda word: re.sub(r"[^\w]", "", word["text"]).casefold()
        (PROJECT / "src" / f"generated_timing_{locale}.rs").write_text(
            f"pub const SCENE_STARTS: [f32; 15] = [{values}];\npub const DURATION: f32 = {durations[locale]:.3f};\n"
        )
    print("Generated aligned narration, captions, and per-language scene timing.")


if __name__ == "__main__":
    main()
