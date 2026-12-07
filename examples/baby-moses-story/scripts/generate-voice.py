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
POST_CTA_HOLD_SECONDS = 2.4
VERSIONS = {
    "es": {
        "lang": "e", "voice": "em_santa", "speed": 0.84,
        "sentences": [
            "En Egipto nació un bebé hebreo llamado Moisés. Su mamá y su hermana Miriam lo querían mucho.",
            "El faraón ordenó que arrojaran al río a los bebés hebreos varones. La familia de Moisés decidió protegerlo.",
            "Por un tiempo, su mamá lo escondió en casa con mucho cuidado.",
            "Luego preparó una canasta de juncos y la cubrió para que no entrara agua.",
            "Con el corazón apretado, dejó la canasta entre los juncos del río Nilo.",
            "Miriam se quedó cerca, mirando para saber qué pasaría con su hermanito.",
            "La hija del faraón encontró la canasta. Al ver al bebé, sintió ternura por él.",
            "Miriam ofreció buscar a una mujer hebrea para cuidar al bebé. Así, su mamá pudo volver a tenerlo en brazos.",
            "Cuando Moisés creció, fue a vivir al palacio con la hija del faraón. Su historia comenzó con una familia valiente y una hermana atenta.",
            "Dale me gusta y suscríbete a Caeli Kids para escuchar más historias de la Biblia. ¡Hasta pronto!",
        ],
    },
    "en": {
        "lang": "a", "voice": "af_bella", "speed": 0.92,
        "sentences": [
            "A Hebrew baby named Moses was born in Egypt. His mother and his sister Miriam loved him very much.",
            "Pharaoh ordered that Hebrew baby boys be thrown into the Nile. Moses' family chose to protect him.",
            "For a while, his mother kept him safely hidden at home.",
            "Then she made a basket from reeds and covered it so water could not get in.",
            "With a heavy heart, she placed the basket among the reeds along the Nile River.",
            "Miriam stayed nearby, watching to see what would happen to her little brother.",
            "Pharaoh's daughter found the basket. When she saw the baby, she felt compassion for him.",
            "Miriam offered to find a Hebrew woman to care for the baby. Then his mother could hold him again.",
            "When Moses grew older, he went to live in the palace with Pharaoh's daughter. His story began with a brave family and a watchful sister.",
            "Please like and subscribe to Caeli Kids for more Bible stories. See you soon!",
        ],
    },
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
        audio_parts.append(np.zeros(round(POST_CTA_HOLD_SECONDS * SAMPLE_RATE), dtype=np.float32))
        cursor += POST_CTA_HOLD_SECONDS
        sf.write(media / f"narration-{locale}.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
        (media / f"captions-{locale}.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
        scene_starts_by_language[locale] = scene_starts
        durations[locale] = cursor
        print(f"{locale}: spoken narration {narration_end:.2f}s; end-card hold {POST_CTA_HOLD_SECONDS:.1f}s; runtime {cursor:.2f}s")

    for locale, starts in scene_starts_by_language.items():
        values = ", ".join(f"{value:.3f}" for value in [*starts[:9], starts[9]])
        words = json.loads((media / f"captions-{locale}.json").read_text())["cues"]
        flat_words = [word for cue in words for word in cue["words"]]
        normalized = lambda word: re.sub(r"[^\w]", "", word["text"]).casefold()
        like_word = "gusta" if locale == "es" else "like"
        subscribe_word = "suscríbete" if locale == "es" else "subscribe"
        like_start = next(w["start"] for w in flat_words if normalized(w) == like_word)
        subscribe_start = next(w["start"] for w in flat_words if normalized(w) == subscribe_word)
        (PROJECT / "src" / f"generated_timing_{locale}.rs").write_text(
            f"pub const SCENE_STARTS: [f32; 10] = [{values}];\npub const DURATION: f32 = {durations[locale]:.3f};\npub const LIKE_START: f32 = {like_start:.3f};\npub const SUBSCRIBE_START: f32 = {subscribe_start:.3f};\n"
        )
    print("Generated aligned narration, captions, and per-language scene timing.")


if __name__ == "__main__":
    main()
