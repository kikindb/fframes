# Video projects

Three rendered projects demonstrate short-form video production with fframes. Each directory
contains the Rust video, media-generation scripts, credits and final MP4.

| Project | Format | Details |
| --- | --- | --- |
| [Super Enrique World](super-enrique-world/README.md) | 30 s, 1920 × 1080 | Gameplay promo with the character atlas, title cards and an original synthesized score. [Watch the video](super-enrique-world/out.mp4). |
| [Santa Claus story — español](santa-claus-story/README.md) | 45 s, 1080 × 1920 | Spanish narration, word-by-word karaoke captions, nine storybook scenes and festive soundtrack. [Ver el video](santa-claus-story/out.mp4). |
| [The Story of Santa Claus — English](santa-claus-story-en/README.md) | 45 s, 1080 × 1920 | English narration, word-by-word karaoke captions, matching storybook scenes and an original score. [Watch the video](santa-claus-story-en/out.mp4). |

## Render a project

From its directory, use the project-specific setup instructions in its README, then render:

```sh
cargo run --release -- render
```

The CLI can also inspect media and analyze the finished audio mix:

```sh
cargo run --release -- inspect
cargo run --release -- audio analyze
```

The two Santa projects share nine original illustrations, a gentle camera move, consistent
titles and 58 px karaoke captions. The Spanish narration uses local Kokoro voice em_santa; the
English narration uses local Kokoro voice af_heart. Both caption files are generated from the
scripts in each project.

The Spanish score is Mixkit's **Santa Claus is Here!** by Diego Nava, cut and mixed as
background music. Mixkit permits its free stock music in social-media videos and online ads,
with restrictions on standalone music distribution and video games. The regeneration script
downloads it to a temporary directory; neither the source track nor the separate music cut is
committed. See [Mixkit's music license](https://mixkit.co/license/modal/musicFree/).

The Super Enrique atlas is fetched from the linked game repository for local rendering and is
not mirrored here because that repository does not declare an asset license. See its
[preparation script](super-enrique-world/scripts/prepare-assets.mjs).
