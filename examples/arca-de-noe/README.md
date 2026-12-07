# El Arca de Noé

A gentle Caeli Kids storybook retelling for children. The video uses eight distinct original illustrations, slow pans and zooms, Kokoro narration, word-aligned karaoke captions, and the same Mixkit track as the Padre Nuestro video.

## Deliverables

- `out.mp4` — vertical H.264/AAC video.
- `media/scene-01.png` through `media/scene-08.png` — original full-screen illustrations.
- `media/narration.wav` — Spanish em_santa narration.
- `media/story-captions.json` — word-level caption timing.
- `media/father-prayer.mp3` — “Song of Kindness” by Diego Nava.
- `ASSET-CREDITS.md` — illustration, voice, and music credits.
- `scripts/generate-voice.py` — rebuilds narration and caption data.

# Rebuilding the video

Each language is a standalone workspace package with its own narration, word-level captions, eight original illustrations, licensed music, and asset credits.

```sh
uv run --project arca-de-noe python arca-de-noe/scripts/generate-voice.py
cd examples/arca-de-noe
cargo run --release -p arca-de-noe -- render
```

Running the render command from this folder writes `out.mp4` next to the source and media. The Spanish cut is 62 seconds; the American English cut is 61 seconds. Both are vertical 1080 × 1920 at 30 fps.
