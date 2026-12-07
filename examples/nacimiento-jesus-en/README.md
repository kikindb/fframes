# The Birth of Jesus

A 54.53-second illustrated children's story in American English, narrated with the Kokoro `af_bella` voice.
The video uses nine original illustrations, word-timed karaoke captions, and the same music as
the Our Father video: “Song of Kindness” by Diego Nava.

## Files

- `out.mp4`: vertical H.264/AAC video, 1080 × 1920, 30 fps.
- `media/illustrations/scene-*.png`: original full-quality illustrations.
- `media/scene-*.jpg`: optimized images used by the renderer.
- `media/narration.wav`: American English narration.
- `media/story-captions.json`: word-by-word caption timings.
- `media/father-prayer.mp3`: the same music track used in the Our Father video.
- `ASSET-CREDITS.md`: illustration, narration, music, and Bible passage credits.
- `PRODUCTION-PLAN.md`: final runtime and scene timing.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p nativity-of-jesus -- render
```

The render writes `out.mp4` in this directory. The ending invites viewers to like and subscribe
to Caeli Kids. It is not uploaded or published automatically.
