# Caeli Kids Prayer Video Workflow

Use this guide for future child-friendly prayer videos in the Caeli Kids series.

## Visual format

- Render vertical at 1080 × 1920, 30 fps.
- Keep the warm, painterly storybook look, deep blue shadows, soft gold highlights, and readable cream-and-gold text used by the existing channel videos.
- For a still illustration, add a slow Ken Burns move with a small zoom and gentle drift. Sparse, softly pulsing SVG sparkles can add life without distracting from the prayer.
- The movement is rendered frame by frame into the MP4. A GIF file is not needed for camera motion or small animated accents.

## Narration and captions

- Make separate localized projects for Spanish and English, with the full traditional prayer in each language.
- Use a calm, child-friendly voice and deliberate pauses between prayer lines. Keep the prayer unhurried, then leave only a short breathing space before the closing invitation.
- Generate word-level caption timings from the narration audio and use karaoke highlighting. Check that each cue fits the caption panel and that the narration does not overlap the end of the video.
- Keep the like-and-subscribe invitation localized. Time the end-card transition and its buttons to the spoken “like” and “subscribe” words.

## Closing animation

- Fade and lift the closing card into view, then bring in the like and subscribe buttons one after the other.
- Use a small heart pulse for the like button and a brief bell ring for subscribe. Keep the animation gentle and readable for children.
- End the video shortly after the invitation. Fade the music over the final seconds so the ending does not feel silent or abrupt.

## Music and credits

- Pick a calm instrumental that supports prayer and is licensed for the intended platforms. Record the track title, creator, source page, and license in `ASSET-CREDITS.md`.
- Keep the track link and license evidence with the project. A free-use license can still receive automated Content ID claims; keep enough information to resolve one.

## Build and publish

- Keep narration generation, caption data, embedded media, and credits in each language project so it can be rebuilt independently.
- Run `cargo run --release -p <package> -- render` from that example's directory. The CLI writes `out.mp4` into the current directory; running from the workspace root writes it there instead.
- Confirm the encoded duration and 1080 × 1920 dimensions after rendering, and inspect frames around the opening, prayer captions, and animated end card.
- When publishing, select the Caeli Kids channel explicitly and set the video's audience as made for kids. Public visibility should follow the user's instruction for that upload.
