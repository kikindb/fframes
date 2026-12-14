"""Generate localized Kokoro narration and phoneme-timed karaoke captions."""

import json
import re
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24_000
PAUSE_SECONDS = 0.3
POST_CTA_HOLD_SECONDS = 3.0
VERSIONS = json.loads((PROJECT / "narration.json").read_text())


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
        source_music, music_rate = sf.read(media / "father-prayer.mp3", dtype="float32", always_2d=True)
        overlap = min(round(2.0 * music_rate), len(source_music) // 4)
        fade = np.linspace(0.0, np.pi / 2.0, overlap, endpoint=False, dtype=np.float32)[:, None]
        loop = np.concatenate([
            source_music[:-overlap],
            source_music[-overlap:] * np.cos(fade) + source_music[:overlap] * np.sin(fade),
        ])
        target_samples = round(cursor * music_rate)
        repeats = int(np.ceil(target_samples / len(loop)))
        music = np.tile(loop, (repeats, 1))[:target_samples].copy()
        fade_samples = min(round(3.0 * music_rate), len(music))
        music[-fade_samples:] *= np.linspace(1.0, 0.0, fade_samples, dtype=np.float32)[:, None]
        music_out = media / f"music-{locale}.mp3"
        with tempfile.TemporaryDirectory(prefix="moses-music-") as temp_dir:
            wav_path = Path(temp_dir) / "music.wav"
            sf.write(wav_path, music, music_rate, subtype="PCM_16")
            subprocess.run([
                "ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(wav_path),
                "-ar", "48000", "-ac", "2", "-b:a", "192k", str(music_out),
            ], check=True)
        scene_starts_by_language[locale] = scene_starts
        durations[locale] = cursor
        print(f"{locale}: spoken narration {narration_end:.2f}s; end-card hold {POST_CTA_HOLD_SECONDS:.1f}s; runtime {cursor:.2f}s")

    for locale, starts in scene_starts_by_language.items():
        values = ", ".join(f"{value:.3f}" for value in starts)
        words = json.loads((media / f"captions-{locale}.json").read_text())["cues"]
        flat_words = [word for cue in words for word in cue["words"]]
        normalized = lambda word: re.sub(r"[^\w]", "", word["text"]).casefold()
        like_word = "gusta" if locale == "es" else "like"
        subscribe_word = "suscríbete" if locale == "es" else "subscribe"
        like_start = next(w["start"] for w in flat_words if normalized(w) == like_word)
        subscribe_start = next(w["start"] for w in flat_words if normalized(w) == subscribe_word)
        (PROJECT / "src" / f"generated_timing_{locale}.rs").write_text(
            f"pub const SCENE_STARTS: [f32; 27] = [{values}];\npub const DURATION: f32 = {durations[locale]:.3f};\npub const LIKE_START: f32 = {like_start:.3f};\npub const SUBSCRIBE_START: f32 = {subscribe_start:.3f};\n"
        )
    print("Generated aligned narration, captions, repeated music beds, and per-language scene timing.")


if __name__ == "__main__":
    main()
