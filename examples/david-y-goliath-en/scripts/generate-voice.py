"""Generate Kokoro narration and weighted word-timed karaoke captions."""
import json, re, subprocess
from pathlib import Path
import numpy as np
import soundfile as sf
from kokoro import KPipeline

PROJECT = Path(__file__).resolve().parents[1]
SAMPLE_RATE = 24000
VOICE = 'af_bella'
LANG = 'a'
SPEED = 0.92
PAUSE = 0.45
END_CARD_HOLD = 5.0
SENTENCES = ['Long ago, two armies prepared to fight in the Valley of Elah.', 'Each day, the giant Goliath challenged Israel. The people were afraid.', 'David came to bring food to his brothers. When he heard Goliath, he asked why no one answered.', 'David told King Saul he would go.', 'Saul offered David his armor, but it was too heavy. David took it off.', 'At a stream, David chose five smooth stones for his sling.', 'He walked toward Goliath, trusting God to help him.', 'David placed a stone in his sling and let it fly.', 'Goliath fell, and Israel’s army found courage again. The story reminds us that courage can grow when we trust God and use what we have wisely.', 'Please like this video and subscribe to Caeli Kids for more stories.']

def weight(token: str) -> int:
    letters = re.sub(r"[^\w]", "", token, flags=re.UNICODE).lower()
    syllables = max(1, len(re.findall(r"[aeiouáéíóúü]+", letters)))
    punctuation = 2 if token[-1:] in ".!?;:" else (1 if token[-1:] == "," else 0)
    return max(2, syllables * 3 + punctuation)

def main() -> None:
    pipeline = KPipeline(lang_code=LANG, repo_id="hexgrad/Kokoro-82M")
    audio_parts, cues, scene_starts = [], [], []
    like_start = subscribe_start = 0.0
    cursor = 0.0
    silence = np.zeros(round(PAUSE * SAMPLE_RATE), dtype=np.float32)
    for index, sentence in enumerate(SENTENCES):
        scene_starts.append(round(cursor, 3))
        chunks = [chunk for _, _, chunk in pipeline(sentence, voice=VOICE, speed=SPEED)]
        audio = np.concatenate(chunks).astype(np.float32, copy=False)
        duration = len(audio) / SAMPLE_RATE
        tokens = sentence.split()
        weights = [weight(token) for token in tokens]
        spoken = max(0.2, duration - 0.12)
        token_times, word_cursor = [], cursor
        for token, word_weight in zip(tokens, weights):
            word_start = word_cursor
            word_cursor += spoken * word_weight / sum(weights)
            token_times.append({"text": token, "start": round(word_start, 3), "end": round(word_cursor, 3)})
        if index == len(SENTENCES) - 1:
            starts_by_word = {re.sub(r"[^\w]", "", word["text"]).lower(): word["start"] for word in token_times}
            like_start = starts_by_word.get("like", cursor)
            subscribe_start = starts_by_word.get("suscríbete", starts_by_word.get("subscribe", cursor))
        # Split long captions into short centered blocks while preserving their word timings.
        for start in range(0, len(token_times), 6):
            group = token_times[start:start + 6]
            cues.append({"start": group[0]["start"], "end": group[-1]["end"], "words": group})
        audio_parts.append(audio)
        cursor += duration
        if index < len(SENTENCES) - 1:
            audio_parts.append(silence)
            cursor += PAUSE
        print(f"{index + 1}/{len(SENTENCES)}: {duration:.2f}s")
    narration_end = cursor
    duration = narration_end + END_CARD_HOLD
    sf.write(PROJECT / "media/narration.wav", np.concatenate(audio_parts), SAMPLE_RATE, subtype="PCM_16")
    (PROJECT / "media/story-captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2) + "\n")
    starts = ", ".join(f"{value:.3f}" for value in scene_starts)
    (PROJECT / "src/generated_timing.rs").write_text(f"pub const SCENE_STARTS: [f32; 10] = [{starts}];\npub const DURATION: f32 = {duration:.3f};\npub const LIKE_START: f32 = {like_start:.3f};\npub const SUBSCRIBE_START: f32 = {subscribe_start:.3f};\n")
    subprocess.run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(PROJECT / "media/father-prayer.mp3"), "-t", f"{duration:.3f}", "-vn", "-c:a", "libmp3lame", "-b:a", "192k", str(PROJECT / "media/music-bed.mp3")], check=True)
    print(f"Narration: {narration_end:.2f}s; end card hold: {END_CARD_HOLD:.1f}s; runtime: {duration:.2f}s; {VOICE} at {SPEED}x.")

if __name__ == "__main__": main()
