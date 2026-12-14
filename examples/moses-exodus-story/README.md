# Moses and the Exodus

A long-form, bilingual Caeli Kids retelling of Moses' story from his birth through the Israelites' crossing of the sea (Exodus 1–14). Each edition uses 26 original horizontal storybook illustrations, slow camera movement and cross-fades, Kokoro narration, word-timed karaoke captions, and “Song of Kindness” by Diego Nava.

## Deliverables

- `moses-exodus-story-es.mp4` and `moses-exodus-story-en.mp4` — localized 1920 × 1080, 30 fps H.264/AAC videos.
- `media/scene-*.png` — 26 original 16:9 illustrations used in both editions.
- `media/narration-es.wav` and `media/narration-en.wav` — Spanish `em_santa` and American English `af_bella` narration.
- `media/captions-es.json` and `media/captions-en.json` — word-timed karaoke captions aligned to the generated speech.
- `ASSET-CREDITS.md` — illustration, narration, music, and biblical source credits.
- `PRODUCTION-PLAN.md` — runtime recommendation, measured runtimes, and scene timing.

## Rebuild

```sh
uv sync --locked --project examples/moses-exodus-story
uv run --project examples/moses-exodus-story python examples/moses-exodus-story/scripts/generate-voice.py
cargo run --release -p moses-exodus-story -- --language spanish render --output examples/moses-exodus-story/moses-exodus-story-es.mp4
cargo run --release -p moses-exodus-story -- --language english render --output examples/moses-exodus-story/moses-exodus-story-en.mp4
```

The voice script uses Kokoro's phoneme timings for Spanish and token timings for English. It writes scene timing constants and localized music beds long enough for each render. The source music remains in `media/father-prayer.mp3`.

## Review

```sh
cargo run --release -p moses-exodus-story -- --language spanish inspect --every 30s --fail-on warning
cargo run --release -p moses-exodus-story -- --language english inspect --every 30s --fail-on warning
ffprobe -v error -show_entries format=duration:stream=codec_name,width,height,r_frame_rate,codec_type -of json examples/moses-exodus-story/moses-exodus-story-es.mp4
ffprobe -v error -show_entries format=duration:stream=codec_name,width,height,r_frame_rate,codec_type -of json examples/moses-exodus-story/moses-exodus-story-en.mp4
```

No video was uploaded or published.
