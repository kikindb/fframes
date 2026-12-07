# David and Goliath

A localized Caeli Kids Bible story for children. Vertical 1080 × 1920, 30 fps. Runtime: 62.20 seconds. It uses nine original storybook illustrations, Kokoro narration (American English, `af_bella`), timed karaoke captions, “Song of Kindness” by Diego Nava, and a localized Caeli Kids like/subscribe closing card. The story paraphrases 1 Samuel 17; no direct Bible quotations are used.

## Scene timing

- 0:00–0:05 — The Valley of Elah
- 0:05–0:11 — Goliath Challenges Israel
- 0:11–0:18 — David Brings Food
- 0:18–0:21 — David Volunteers
- 0:21–0:27 — Armor That Does Not Fit
- 0:27–0:32 — Five Smooth Stones
- 0:32–0:37 — David Steps Forward
- 0:37–0:41 — The Sling and Stone
- 0:41–0:52 — Israel Finds Courage
- 0:52–1:02 — Caeli Kids: Please like this video and subscribe to Caeli Kids for more stories.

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
uv sync --locked --project examples/david-y-goliath-en
uv run --locked --project examples/david-y-goliath-en python examples/david-y-goliath-en/scripts/generate-voice.py
cargo run --release -p david-y-goliath-en -- render -o examples/david-y-goliath-en/out.mp4
```

The voice script writes the word-timed captions, actual scene cut and button animation timings, nominal duration, and a copy of the specified music bed trimmed to runtime. Publishing was not performed.
