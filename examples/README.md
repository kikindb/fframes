# Video projects

Rendered examples demonstrate short-form video production with fframes. Each project directory
contains its Rust video, media-generation scripts, credits and final MP4.

| Project | Format | Details |
| --- | --- | --- |
| [Super Enrique World](super-enrique-world/README.md) | 30 s, 1920 × 1080 | Gameplay promo with the character atlas, title cards and an original synthesized score. [Watch the video](super-enrique-world/out.mp4). |
| [Santa Claus story — español](santa-claus-story/README.md) | 45 s, 1080 × 1920 | Spanish narration, word-by-word karaoke captions, nine storybook scenes and festive soundtrack. [Ver el video](santa-claus-story/out.mp4). |
| [The Story of Santa Claus — English](santa-claus-story-en/README.md) | 45 s, 1080 × 1920 | English narration, word-by-word karaoke captions, matching storybook scenes and an original score. [Watch the video](santa-claus-story-en/out.mp4). |
| [Los Reyes Magos](reyes-magos-story/README.md) | 65 s, 1080 × 1920 | Historia navideña en español, nueve ilustraciones, narración, subtítulos karaoke y cierre de Caeli Kids. [Ver el video](reyes-magos-story/out.mp4). |
| [The Three Magi](reyes-magos-story-en/README.md) | 65 s, 1080 × 1920 | English version with narration, timed captions and a Caeli Kids outro. [Watch the video](reyes-magos-story-en/out.mp4). |
| [Angelito de mi guarda](angelito-de-mi-guarda/README.md) | 41 s, 1080 × 1920 | Oración para dormir en español con ilustración animada y narración. [Ver el video](angelito-de-mi-guarda/out.mp4). |
| [Angel of God, My Guardian Dear](guardian-angel-prayer/README.md) | 41 s, 1080 × 1920 | English bedtime prayer with animated storybook art and narration. [Watch the video](guardian-angel-prayer/out.mp4). |
| [Padre Nuestro](padre-nuestro/README.md) | 47 s, 1080 × 1920 | Oración en español con subtítulos karaoke y cierre animado. [Ver el video](padre-nuestro/out.mp4). |
| [The Lord's Prayer](our-father-prayer/README.md) | 47 s, 1080 × 1920 | English prayer with word-timed captions and Caeli Kids outro. [Watch the video](our-father-prayer/out.mp4). |
| [Persignarse / The Sign of the Cross](persignarse-caeli-kids/README.md) | 47 s each, 1080 × 1920 | Bilingual guided video with matching Spanish and English versions. [Español](persignarse-caeli-kids/out-es.mp4) · [English](persignarse-caeli-kids/out-en.mp4). |
| [Bendición de los Alimentos](bendicion-de-los-alimentos/README.md) | 47 s, 1080 × 1920 | Oración infantil en español con tres ilustraciones originales. [Ver el video](bendicion-de-los-alimentos/out.mp4). |
| [Blessing Before Meals](blessing-before-meals/README.md) | 47 s, 1080 × 1920 | English children's prayer with original family illustrations. [Watch the video](blessing-before-meals/out.mp4). |
| [Oración del Ave María](ave-maria-prayer/README.md) | 52 s, 1080 × 1920 | Narración y subtítulos karaoke en español con escenas originales. [Ver el video](ave-maria-prayer/out.mp4). |
| [The Hail Mary](hail-mary-prayer/README.md) | 52 s, 1080 × 1920 | English prayer with narration, captions and original illustrations. [Watch the video](hail-mary-prayer/out.mp4). |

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

The Santa and Reyes Magos projects share nine original illustrations, a gentle camera move,
consistent titles and timed karaoke captions. The prayer projects include localized Kokoro
narration, custom storybook art and Caeli Kids closing cards. Follow each project README for its
voice, music licensing and regeneration steps.

The Spanish score is Mixkit's **Santa Claus is Here!** by Diego Nava, cut and mixed as
background music. Mixkit permits its free stock music in social-media videos and online ads,
with restrictions on standalone music distribution and video games. The regeneration script
downloads it to a temporary directory; neither the source track nor the separate music cut is
committed. See [Mixkit's music license](https://mixkit.co/license/modal/musicFree/).

The Super Enrique atlas is fetched from the linked game repository for local rendering and is
not mirrored here because that repository does not declare an asset license. See its
[preparation script](super-enrique-world/scripts/prepare-assets.mjs).
