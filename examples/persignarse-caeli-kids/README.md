# Persignarse / The Sign of the Cross

Two localized Caeli Kids videos, in Spanish and American English, teaching children the sign of the cross. Each version is 47 seconds, vertical 1080 × 1920 at 30 fps. The length leaves calm pauses to follow the forehead, chest, and shoulder movements, plus a short animated closing card.

## Deliverables

- `out-es.mp4` — Spanish version with `em_santa` narration and Spanish word-timed karaoke captions.
- `out-en.mp4` — American English version with `af_bella` narration and English word-timed karaoke captions.
- `media/scene-01-intro.jpg`, `scene-02-step-01-forehead.jpg` through `scene-06-step-05-amen.jpg`, `scene-07-closing.jpg` — original storybook illustrations shared by both versions.
- `media/narration-es.wav`, `media/narration-en.wav` and `media/captions-es.json`, `captions-en.json` — localized narration and word timings.
- `media/song-of-kindness.mp3` — the same music track as the Caeli Kids Our Father video.
- `ASSET-CREDITS.md` — illustration, music, and narration credits.

## Rebuild

```sh
uv run --project examples/persignarse-caeli-kids --locked python examples/persignarse-caeli-kids/scripts/generate-voice.py
cargo run --release -p persignarse-caeli-kids --bin persignarse-caeli-kids -- render -o examples/persignarse-caeli-kids/out-es.mp4
cargo run --release -p persignarse-caeli-kids --bin sign-of-the-cross-en -- render -o examples/persignarse-caeli-kids/out-en.mp4
```
