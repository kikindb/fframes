# Caeli Kids Master Video Prompt

Use this reusable prompt to plan and produce Caeli Kids videos on different topics and in different formats. Fill in the production brief once at the beginning; all later instructions refer back to it. Analyze runtime and scene count for each topic instead of carrying them over from an earlier video.

## Master prompt

```text
PRODUCTION BRIEF — fill these values once

Topic: [TOPIC]
Video type: [tutorial, story, prayer, reflection, explainer, or other]
Audience and age range: [AUDIENCE]
Languages and locales: [Spanish and American English]
Narration voices: [em_santa for Spanish; af_bella for American English, if available]
Visual style/reference: [Caeli Kids storybook style and any supplied reference images]
Image generator: [Codex built-in ImageGen]
Illustrations: [AT LEAST 4 distinct images; no maximum]
Video format: [vertical 9:16, 1080 × 1920, 30 fps]
Music: [EXACT TRACK TITLE, CREATOR, SOURCE, AND LICENSE; if none, ask before selecting]
Closing invitation: [LOCALIZED CTA OR NONE]
Deliverables: [SEPARATE MP4 FILES, ILLUSTRATIONS, NARRATION, CAPTIONS, AND CREDITS]
Publishing: [DO NOT UPLOAD unless I explicitly ask]

Use this production brief as the single source of truth. Do not ask me to repeat or re-enter these values, and do not introduce conflicting values elsewhere in the prompt.

Plan the video for the topic and audience in the production brief. Before producing media, recommend the best runtime. Base it on the complexity of the message, the audience's age, narration pace, the time needed to understand or follow each scene, and the closing invitation. Give a concise scene-by-scene timing plan. Do not assume a fixed duration from another video. After generating the narration, compare its actual length with the plan and adjust scene holds or runtime so the video stays clear without padding.

Write natural, simple narration for each requested language. Keep the tone warm and unhurried. Adapt phrasing to each language instead of translating literally. For faith-related topics, do not invent religious quotations or attribute phrases to a source unless the wording is verified and the attribution is requested.

Plan narration and visuals together. Use Codex's built-in ImageGen tool to create original illustrations. Generate at least four distinct images for the video; four is a minimum, not a target or cap. Choose the final count from the topic, runtime, and scene plan, and add as many images as needed to show every meaningful action and story beat clearly. Use one distinct image for each meaningful action in a tutorial and each major beat in a story. Do not combine sequential actions into one confusing pose. Keep characters and art style consistent across scenes by using supplied or previously generated images as identity references. Make left and right directions clear from the character's perspective and consistent with the narration. Leave uncluttered space for the title and captions. Do not put words, logos, or watermarks inside the art. Use the illustrations as the main scenes; do not replace them with SVG drawings.

Animate the images with restrained pans, zooms, and gentle fades. Keep each instructional image on screen while its narration is heard and leave time for viewers to follow the action. Match each image interval to its narration. Avoid movement that competes with faces, hands, or captions.

For TikTok versions, keep hooks, titles, captions, and end cards inside a platform-safe central area, away from top navigation, the right interaction rail, and bottom username/description/audio overlays. Use `examples/caelikids-tiktok-safe-zones.md` as the current Caeli Kids baseline, then inspect the live in-app preview because TikTok overlays can vary by device and app version. Keep TikTok-specific layout changes isolated from YouTube renders.

Generate word-timed karaoke captions from the finished narration. Align each word to when it is spoken; do not divide a sentence's duration evenly across its words. Use large, high-contrast text in a discreet caption panel. Center each caption block horizontally and vertically inside that panel, including cues that wrap to multiple lines. Keep captions clear of faces and important actions. Check every cue for fit; shorten or split an overlong phrase rather than letting it clip or suppress the caption track.

Use the music listed in the production brief, softly below narration with suitable fades. If the specified track is unavailable, stop and tell me; do not substitute music without asking.

If the production brief includes a closing invitation, create a friendly Caeli Kids end card, localize the invitation, and leave enough screen time to read it. Time any button animation to the spoken invitation. End soon after the narration and fade the music gently.

Deliver the files listed in the production brief. Credit the illustrations, music, and narration. Review every render at the opening, each major scene or instructional step, transitions, caption-heavy moments, and the closing card. Confirm dimensions, duration, audio, caption timing and placement, and that inspection reports no rendering warnings. Follow the publishing instruction in the production brief; do not upload or publish without explicit authorization.
```

## Production notes

- Always generate at least four distinct illustrations with Codex ImageGen. There is no maximum: choose more when the narration or scene plan needs them. Keep the minimum even for a simple topic, and give each distinct action its own clear image.
- Generate the narration before final caption timing. Check word timing against the spoken audio and inspect the longest cues in both languages. An overflowing caption cue can make the renderer hide the whole caption track.
- Center the actual caption block inside its panel for each cue. A fixed bottom alignment can leave short and multi-line cues visibly off-center.
- Keep the closing card readable without covering faces. Avoid a long silent gap before or after the invitation.
- Keep each version rebuildable with its localized narration and captions, media, and `ASSET-CREDITS.md`. If uploading is explicitly requested, confirm the destination channel and set the audience accurately for children's content.
- For TikTok, use the documented safe-zone baseline and recheck the in-app preview for UI collisions in every language.

## Review commands

Run each package's `inspect` command with `--fail-on warning`. Use a coarse interval to check layout and media errors, then inspect frames at meaningful scenes and transitions. Use `ffprobe` to confirm the planned duration, dimensions, frame rate, and audio in both MP4 files. Check that captions remain readable and centered in every requested language, especially the longest cues.
