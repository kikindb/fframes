# Super Enrique World — promo

A 30-second, 16:9 promotional video for the browser platformer. The film is 1920×1080 at
30 fps and uses fframes with Skia on Metal on macOS. It introduces Enrique's relay mission,
the nine worlds and 45 routes, the platforming/pulse mechanics, guardian fights, and a browser
play call-to-action.

## Files

- `out.mp4` — final rendered H.264/AAC video
- `src/lib.rs` — animation, title cards, scenes, and soundtrack map
- `media/atlas_game.png` — local PNG conversion of the game's sprite atlas (generated, excluded from Git)
- `media/night-signal.wav` — 30-second synthesized score
- `scripts/generate-score.mjs` — regenerates the score

The character animation atlas and Workshop melody/bass motif come from the game repository:
[giruagent/super-enrique-world](https://github.com/giruagent/super-enrique-world),
`public/character/atlas_game.webp` and `src/game/audio.ts`. That source repository has no
declared license, so the source atlas and local conversion are excluded from this repository.
The preparation script fetches the atlas locally when rebuilding.

## Rebuild

From this directory, run:

```sh
node scripts/prepare-assets.mjs
node scripts/generate-score.mjs
cargo run --release -- render
```

The render command writes `out.mp4` in the current directory. The CLI can render individual
frames, create a contact sheet, inspect for missing media, and analyze the audio mix.
