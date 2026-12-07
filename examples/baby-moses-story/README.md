# Baby Moses

Bilingual Caeli Kids Bible story for children, rendered as separate Spanish and American English vertical videos (1080 × 1920, 30 fps). Nine original storybook illustrations show the story's distinct beats. Narration is localized and word-timed with Kokoro; the same “Song of Kindness” music from the Padre Nuestro video plays softly beneath both versions.

## Deliverables

- `baby-moses-story-es.mp4` and `baby-moses-story-en.mp4` — separate H.264/AAC videos.
- `media/scene-*.png` — nine original illustrations, used in both versions.
- `media/narration-es.wav` and `media/narration-en.wav` — Spanish `em_santa` and American English `af_bella` narration.
- `media/captions-es.json` and `media/captions-en.json` — phoneme-aligned word-timed karaoke captions.
- `ASSET-CREDITS.md` — illustration, narration, music, and biblical source credits.
- `PRODUCTION-PLAN.md` — initial recommendation, measured scene timing, and illustration prompt set.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p baby-moses-story -- --language spanish render --output examples/baby-moses-story/baby-moses-story-es.mp4
cargo run --release -p baby-moses-story -- --language english render --output examples/baby-moses-story/baby-moses-story-en.mp4
```

The voice generation script uses Kokoro's predicted phoneme alignment for Spanish and predicted token timestamps for English. It writes localized timing constants used by the renderer, so each image remains on screen throughout its matching sentence.

## Review

```sh
cargo run --release -p baby-moses-story -- --language spanish inspect --every 5s --fail-on warning
cargo run --release -p baby-moses-story -- --language english inspect --every 5s --fail-on warning
ffprobe -v error -show_entries format=duration:stream=codec_name,width,height,r_frame_rate,codec_type -of json examples/baby-moses-story/baby-moses-story-es.mp4
ffprobe -v error -show_entries format=duration:stream=codec_name,width,height,r_frame_rate,codec_type -of json examples/baby-moses-story/baby-moses-story-en.mp4
```

The project builds and renders locally. Publishing or uploading was not performed.
