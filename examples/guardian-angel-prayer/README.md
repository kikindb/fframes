# Angel of God, My Guardian Dear

A gentle 41-second vertical bedtime prayer video (1080 × 1920, 30 fps), illustrated in the same warm storybook style as the Caeli Kids Reyes Magos and Santa Claus videos. It includes a slow, gently animated illustration, locally generated Kokoro narration, word-timed karaoke captions, quiet background music, and a short Caeli Kids closing card.

## Files

- `out.mp4` — rendered H.264/AAC video.
- `media/guardian-prayer.jpg` — original storybook illustration made for this prayer.
- `media/narration.wav` — local Kokoro narration.
- `media/story-captions.json` — generated word-level caption timings.
- `media/gentle-night.mp3` — soft instrumental backing, carried over from the existing Caeli Kids video set.
- `src/lib.rs` — video scene, captions, animation and audio mix.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p guardian-angel-prayer -- render
```
