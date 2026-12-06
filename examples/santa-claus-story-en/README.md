# The Story of Santa Claus

A 50-second vertical story (1080 × 1920, 30 fps), narrated in American English with word-by-word
karaoke captions. Nine original, coordinated storybook paintings give the film one visual style;
fframes adds a subtle camera move, scene titles and captions. It renders with fframes, Skia and
Metal on macOS. A five-second Caeli Kids outro asks viewers to like and subscribe.

## Files

- `out.mp4` — finished H.264/AAC video.
- `assets/scene-contact-sheet.jpg` — preview of all nine scenes.
- `src/lib.rs` — scene timing, image framing, timed captions and audio mix.
- `media/scene-*.jpg` — nine original storybook illustrations, optimized for video playback.
- `media/narration.wav` — local Kokoro `af_heart` voice, rendered offline.
- `media/story-captions.json` — generated word timings for the spoken script.
- `media/winter-story.wav` — original synthesized holiday score.
- `assets/archive/` — the previous public-domain period illustrations, retained as optional alternatives.
- `scripts/generate-voice.py`, `scripts/generate-media.mjs` — voice, captions and score generation.

The final version uses 58 px karaoke captions and a reduced music level. The voice and score are
mixed separately to keep narration clear.

## Rebuild

The first step creates a project-local Python environment and downloads the free Kokoro model
weights into an ignored cache directory. Nothing is installed globally.

```sh
uv python install 3.12
uv sync --locked
node scripts/generate-media.mjs
cargo run --release -p santa-claus-story-en -- render
```

Kokoro's model weights are Apache-2.0. The `af_heart` English voice is listed as grade A in the
model's [voice catalog](https://huggingface.co/hexgrad/Kokoro-82M/blob/main/VOICES.md). See
`ASSET-CREDITS.md` for artwork details and optional free asset sources.
