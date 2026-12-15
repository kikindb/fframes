# Las Posadas

Four revised Caeli Kids exports are generated locally in `outputs/`. The directory is ignored by Git. Run the rebuild command below to recreate the MP4s.

| Platform | Spanish | American English |
| --- | --- | --- |
| YouTube Shorts | [shorts-es.mp4](outputs/shorts-es.mp4) | [shorts-en.mp4](outputs/shorts-en.mp4) |
| TikTok | [tiktok-es.mp4](outputs/tiktok-es.mp4) | [tiktok-en.mp4](outputs/tiktok-en.mp4) |

All exports are 1080 × 1920, 30 fps, H.264 video with AAC audio. Spanish runs 67.7 seconds and English runs 73.7 seconds.

## Assets and source

- `media/scene-01.png` through `scene-15.png` contain original illustrations.
- `media/narration-{es,en}.wav` and `media/captions-{es,en}.json` retain the original voice takes and word timings.
- The `*-paced-*` WAV and JSON files reflect the 1.12× pitch-preserving tempo adjustment.
- `covers/` contains four branded covers. The root also contains TikTok cover and 4:3 profile previews.
- The circular Caeli Kids logo has a transparent exterior and is rendered as a separate 80%-opacity layer throughout. The FFmpeg export uses the same asset.

## Rebuild

The export script requires macOS VideoToolbox, FFmpeg and Python 3.12 with Pillow. From the repository root run

```sh
uv run --project examples/las-posadas python examples/las-posadas/scripts/render-exports.py
```

To regenerate voice takes first, run

```sh
uv run --project examples/las-posadas python examples/las-posadas/scripts/generate-voice.py
uv run --project examples/las-posadas python examples/las-posadas/scripts/sync-fframes.py
```

The exporter uses the included original instrumental arrangement. Delete the generated `production/v3/` cache before rebuilding if scene art or timing changed. To regenerate the music, run `uv run --project examples/las-posadas python examples/las-posadas/scripts/prepare-posadas-music.py`. The FFmpeg script is the reference for the delivered MP4s. The Rust project supplies the fframes preview and inspection implementation.

```sh
uv run --project examples/las-posadas python examples/las-posadas/scripts/generate-covers.py
uv run --project examples/las-posadas python examples/las-posadas/scripts/review-exports.py
```

## Inspection

```sh
cargo run -p las-posadas -- --language es --platform shorts inspect --every 5s --fail-on warning --scale 0.25
cargo run -p las-posadas -- --language en --platform shorts inspect --every 5s --fail-on warning --scale 0.25
cargo run -p las-posadas -- --language es --platform tiktok inspect --every 5s --fail-on warning --scale 0.25
cargo run -p las-posadas -- --language en --platform tiktok inspect --every 5s --fail-on warning --scale 0.25
```

See ASSET-CREDITS.md, PRODUCTION-PLAN.md, MUSIC-AND-MONETIZATION.md and PUBLISHING.md. Nothing was uploaded or scheduled.
