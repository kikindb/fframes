# The Lord's Prayer

A gentle 47-second vertical children's prayer video (1080 × 1920, 30 fps), illustrated in the warm storybook style of Caeli Kids. It includes a gently drifting, twinkling illustration, locally generated Kokoro narration, word-timed karaoke captions, gentle religious music, and an animated Caeli Kids closing card with like and subscribe prompts.

## Files

- `out.mp4` — rendered H.264/AAC video.
- `media/our-father-prayer.jpg` — original storybook illustration for this prayer.
- `media/narration.wav` — locally generated narration.
- `media/story-captions.json` — word-level caption timings.
- `media/father-prayer.mp3` — “Song of Kindness” by Diego Nava, licensed by Mixkit.
- `src/lib.rs` — scene, captions, animation and audio mix.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p our-father-prayer -- render
```
