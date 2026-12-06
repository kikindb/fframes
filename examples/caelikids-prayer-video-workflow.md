# Caeli Kids Master Prompt and Video Workflow

Use this prompt to plan, produce, and review short bilingual Caeli Kids videos. Choose the runtime and number of illustrations for the lesson instead of forcing every topic into the same duration or scene count.

## Master prompt

```text
Create a warm, child-friendly Caeli Kids video about [TOPIC] for children and families.

Before producing anything, recommend a runtime based on the topic's complexity, the audience's age, a calm narration pace, the time needed to understand or follow each scene, and the closing card. Give a short scene-by-scene timing plan. Keep it as short as clarity allows; do not assume a fixed duration.

Make two localized versions of the same video: Spanish and natural American English. Use em_santa for Spanish and af_bella for English when available. Keep sentences simple, warm, and unhurried. Do not translate literally when it sounds unnatural. Do not invent religious quotations or attribute a phrase to a source unless it is verified and requested.

Plan the narration and visuals together. For a lesson with numbered actions or gestures, create one distinct illustration for each action so the viewer can see the exact position or movement being taught. Do not combine several sequential positions into one confusing pose. Add an opening, reflection or explanation, and positive closing illustration when the story needs them. Keep the same characters and art style across the sequence; use a reference image to preserve identity. Make left/right directions unambiguous from the character's perspective and match them in the narration. Use original vertical storybook illustrations with soft natural light and uncluttered space at the top for a title and at the bottom for captions. Do not put text, logos, or watermarks in the art. Use the images as the main scenes; do not replace them with SVG drawings.

Animate the images with restrained pans and zooms and gentle fades. Hold each action image while its narration is heard so children have time to follow it. Keep transitions smooth and avoid movement that competes with faces, hands, or captions.

Generate word-timed karaoke captions from the finished narration. Align each word to when it is spoken; do not divide a sentence's duration evenly across its words. Use large, high-contrast text in a discreet lower panel. Center each caption block horizontally and vertically inside the panel, including when a cue wraps to multiple lines. Keep text away from faces and important actions. Check every cue for fit; shorten or split an overlong phrase rather than letting it clip or suppress the caption track.

Use [EXACT MUSIC TRACK] in both versions, softly below the narration with fades. If that track is unavailable, stop and tell me; do not substitute music without asking.

Finish with a friendly, animated Caeli Kids card. Localize the like-and-subscribe invitation and give the card enough screen time to read. End soon after the spoken invitation, with a gentle music fade.

Deliver separate Spanish and English MP4 files, all final illustrations, narration and caption files, and credits for the illustrations, music, and narration. Review both renders at the opening, every instructional step, transitions, caption-heavy moments, and the closing card. Confirm portrait dimensions, duration, audio, legible centered captions, and no rendering warnings. Do not upload or publish unless I explicitly ask.
```

## Production notes

- Render at 1080 × 1920 and 30 fps. Match the warm, painterly storybook style, natural colors, soft light, and gentle expressions used by Caeli Kids.
- Decide the scene count from the subject. A three-image sequence works for a simple introduction, main idea, and closing. A step-by-step gesture lesson needs a separate visual for each step, plus only the opening and closing scenes it needs.
- For the persignarse lesson, seven illustrations—an opening, five distinct hand positions, and a closing—fit a 47-second runtime. Treat that as a reference for this topic, not a default for future videos.
- Tie each image's on-screen interval to its narration. Leave a brief pause after a movement instruction and keep that step visible during the pause.
- Produce the narration first, then create and check word timings against the audio. Review the longest Spanish and English cues: one overflowing cue can make the renderer hide the entire caption track. Center the actual caption block in its panel for every cue, rather than relying on a fixed bottom alignment.
- Keep the closing card readable without covering faces. Time the button animations to the spoken invitation, and avoid a long silent gap before or after it.
- Keep the requested music track and its license evidence with the project. For this series, “Song of Kindness” by Diego Nava from Mixkit has been reused from the Our Father video. If a requested track is missing, stop and ask before choosing another.
- Keep each version rebuildable with its narration, captions, media, and `ASSET-CREDITS.md`. Localize the metadata and mark uploads as made for kids. Publish only when the user explicitly requests it.

## Review commands

Run each package's `inspect` command with `--fail-on warning`. Use it with a coarse interval for layout and media errors, then inspect extracted frames at every meaningful step and transition. Use `ffprobe` to confirm both MP4 files have audio, the planned duration, and 1080 × 1920 video at 30 fps. Check that the karaoke text remains legible and centered in both languages, especially the longest captions.
