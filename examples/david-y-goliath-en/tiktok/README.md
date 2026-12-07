# TikTok export (EN)

Safe-zone layout and preview checklist: [`../../caelikids-tiktok-safe-zones.md`](../../caelikids-tiktok-safe-zones.md).

- `david-y-goliath-tiktok-en.mp4` — H.264/AAC, vertical 1080×1920 at 30 fps; includes a short localized visual hook and TikTok Studio royalty-free instrumental.
- `illustrations/` — the nine original ImageGen story illustrations.
- `narration.wav` — localized Kokoro narration.
- `captions-word-timed.json` — word-level timings used for karaoke captions.
- `captions.vtt` — phrase captions for external subtitle use.
- `Gentle-Music-DJ-BAI.mp3` — the selected TikTok Studio track.
- `POST-COPY.md` — suggested post caption, hashtags, and AI label setting.
- `ASSET-CREDITS.md` — media credits.

Rebuild from the workspace root with `cargo run --release -p david-y-goliath-en -- --tiktok render -o examples/david-y-goliath-en/tiktok/david-y-goliath-tiktok-en.mp4`. The default render continues to use the existing YouTube soundtrack and destination.
