# Credo de los Apóstoles / The Apostles' Creed

Bilingual Caeli Kids explainer for children, rendered as separate Spanish and American English vertical videos (1080 × 1920, 30 fps). The runtime is adjusted after speech generation so each illustrated scene follows its localized narration, with a short readable closing invitation.

## Deliverables

- `out-es.mp4` and `out-en.mp4` — separate H.264/AAC renders.
- `media/scene-*.png` — nine original illustrations used in both versions.
- `media/narration-es.wav` and `media/narration-en.wav` — Kokoro narration.
- `media/captions-es.json` and `media/captions-en.json` — word-timed karaoke captions.
- `ASSET-CREDITS.md` — illustration, music, narration, and adaptation credits.

## Measured scene plan

The initial 90-second recommendation was shortened after narration generation so the finished videos end soon after the invitation. Times below are scene starts; fades overlap adjacent images by 0.5 seconds.

| Scene | Spanish | American English |
| --- | ---: | ---: |
| Introduction | 0:00 | 0:00 |
| God the Creator | 0:06 | 0:06 |
| Jesus' birth | 0:12 | 0:13 |
| Jesus teaches | 0:16 | 0:19 |
| Death and burial | 0:21 | 0:23 |
| Resurrection | 0:23 | 0:26 |
| Ascension | 0:27 | 0:31 |
| Holy Spirit and Church | 0:30 | 0:34 |
| Forgiveness and hope | 0:35 | 0:41 |
| Closing invitation | 0:48 | 0:55 |
| Finished runtime | 0:55 | 1:02 |

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p credo-apostoles -- --language spanish render --output examples/credo-apostoles/out-es.mp4
cargo run --release -p credo-apostoles -- --language english render --output examples/credo-apostoles/out-en.mp4
```
