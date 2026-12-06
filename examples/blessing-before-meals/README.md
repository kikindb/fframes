# Blessing Before Meals

A gentle 47-second vertical prayer video for children (1080 × 1920, 30 fps), narrated in American English. Three original AI-generated illustrations show a family praying, sharing bread, and enjoying their meal; soft crossfades and camera pans give the sequence a mini-video feel. Includes word-timed karaoke captions and a Caeli Kids closing card.

## Rebuild

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p blessing-before-meals -- render
```

The rendered video is `out.mp4`. The narration and captions can be regenerated with the script above.
