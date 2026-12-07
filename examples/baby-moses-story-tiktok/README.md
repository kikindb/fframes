# Baby Moses — TikTok edition

Separate Spanish and American English Caeli Kids story videos, adapted for TikTok's portrait interface. This package does not modify the YouTube edition in `examples/baby-moses-story`.

## Files

- `baby-moses-story-tiktok-es.mp4` and `baby-moses-story-tiktok-en.mp4` — localized 1080×1920, 30 fps H.264/AAC exports.
- `media/scene-*.png` — ten original story illustrations; each meaningful beat has its own art.
- `media/narration-*.wav` — Kokoro narration (`em_santa` Spanish; `af_bella` American English).
- `media/captions-*.json` — word-timed karaoke cues generated from the final audio.
- `cover-*.png` and `profile-preview-4x3-*.png` — localized cover art and profile-crop checks.
- `ASSET-CREDITS.md`, `TIKTOK-PUBLISHING.md`, `PRODUCTION-PLAN.md` — credits, upload settings, policy notes, and timing.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
uv run scripts/generate-covers.py
cargo run --release -p baby-moses-story-tiktok -- --language spanish render --output examples/baby-moses-story-tiktok/baby-moses-story-tiktok-es.mp4
cargo run --release -p baby-moses-story-tiktok -- --language english render --output examples/baby-moses-story-tiktok/baby-moses-story-tiktok-en.mp4
```

The voice generator aligns Spanish words to predicted phoneme durations and English words to Kokoro token timestamps. Its generated timing constants keep each illustration with the matching narration and reserve a readable close.
