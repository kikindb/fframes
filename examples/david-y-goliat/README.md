# David y Goliat

A localized Caeli Kids Bible story for children. Vertical 1080 × 1920, 30 fps. Runtime: 70,25 seconds. It uses nine original storybook illustrations, Kokoro narration (español latino, `em_santa`), timed karaoke captions, “Song of Kindness” by Diego Nava, and a localized Caeli Kids like/subscribe closing card. The story paraphrases 1 Samuel 17; no direct Bible quotations are used.

## Scene timing

- 0:00–0:06 — El valle de Ela
- 0:06–0:14 — El desafío del gigante
- 0:14–0:23 — David lleva provisiones
- 0:23–0:26 — David se ofrece
- 0:26–0:33 — La armadura de Saúl
- 0:33–0:38 — Cinco piedras lisas
- 0:38–0:43 — David avanza
- 0:43–0:47 — La honda y la piedra
- 0:47–1:00 — Israel recupera el valor
- 1:00–1:10 — Caeli Kids: Dale like y suscríbete a Caeli Kids para descubrir más historias.

## Deliverables

- `out.mp4` — final H.264 video with stereo AAC audio.
- `media/scene-*.png` — nine distinct original illustrations.
- `media/narration.wav` — narration at 24 kHz mono.
- `media/story-captions.json` — timed word-level karaoke captions.
- `media/father-prayer.mp3` — source music from the Padre Nuestro video.
- `media/music-bed.mp3` — the same track trimmed to the runtime with a soft mix and fade.
- `ASSET-CREDITS.md` — credits and license information.

## Rebuild

From the workspace root:

```sh
uv sync --locked --project examples/david-y-goliat
uv run --locked --project examples/david-y-goliat python examples/david-y-goliat/scripts/generate-voice.py
cargo run --release -p david-y-goliat -- render -o examples/david-y-goliat/out.mp4
```

The voice script writes the word-timed captions, actual scene cut and button animation timings, nominal duration, and a copy of the specified music bed trimmed to runtime. Publishing was not performed.
