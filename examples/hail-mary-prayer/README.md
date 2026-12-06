# The Hail Mary

A 52-second vertical children's video (1080 × 1920, 30 fps). It includes a simple introduction, the traditional Hail Mary, American English Kokoro narration, word-timed karaoke captions, three original illustrations with gentle pans and dissolves, instrumental Ave Maria music, and an animated Caeli Kids closing card.

The narration runs 44.05 seconds, including pauses. The remaining 7.95 seconds give the closing card room to settle. The opening scene runs through second 15, the prayer scene from second 15 to 36, and the closing illustration from second 36 to the end.

## Files

- `out.mp4` — final H.264/AAC video.
- `media/scene-01-introduction.png`, `media/scene-02-prayer.png`, `media/scene-03-closing.png` — original illustrations.
- `media/narration.wav` — American English narration using voice `af_bella`.
- `media/story-captions.json` — word-level caption timings.
- `media/ave-maria.mp3` — JosepMonter instrumental music, licensed by Pixabay.
- `ASSET-CREDITS.md` — asset credits and license links.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p hail-mary-prayer -- render
```
