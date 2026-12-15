# Caeli Kids Master Video Prompt

Use this reusable prompt to plan and produce Caeli Kids videos on different topics and in different formats. Fill in the production brief once at the beginning; all later instructions refer back to it. Analyze runtime and scene count for each topic instead of carrying them over from an earlier video.

## Mandatory branding and duration

- YouTube Shorts and TikTok exports must run at least 60 seconds. Target 65–75 seconds of meaningful storytelling.
- Never add empty pauses or filler to reach the minimum. Expand the story with relevant details and measure the finished narration.
- Keep the circular Caeli Kids logo visible from the first frame through the last. Remove the background outside the circle, preserve the artwork inside it, and use 80% opacity. Center it horizontally at the bottom of the video, with a small edge margin. Keep it separate from the subtitle panel.
- Use `examples/las-posadas/media/caeli-kids-logo.png` from the fframes repository. This is the circular logo used in Las Posadas, with a transparent exterior. Load it as an image and set opacity on the rendering layer. Do not generate a replacement or crop the artwork inside the circle. The original source is `caelikids-site/public/images/caeli-kids-logo.webp` in the separate Caeli Kids site checkout.
- Add the logo as an independent fframes rendering layer above the illustrations and captions. Never bake it into ImageGen art. Keep captions and important text in platform-safe zones. The requested bottom logo can fall outside the TikTok safe area, so check the live preview for UI overlap and flag any obstruction.
- Include the circular Caeli Kids logo on every cover. Keep cover branding inside the centered 4:3 profile crop where applicable. Do not add third-party platform watermarks.
- End with an emotional storytelling payoff. Do not request likes, follows, subscriptions or comments.
- Verify the music license and current platform monetization rules, including restrictions on music in videos longer than one minute. Record the sources and any unresolved claims risk.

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
Music: [EXACT TRACK TITLE, CREATOR, SOURCE, AND LICENSE; if unspecified, research a free, commercially reusable track relevant to the topic or create an original arrangement of a verified traditional melody]
Closing invitation: NONE
Deliverables: [SEPARATE MP4 FILES, ILLUSTRATIONS, NARRATION, CAPTIONS, AND CREDITS]
Publishing: [DO NOT UPLOAD unless I explicitly ask; specify destination accounts, visibility and timing if authorized]

Use this production brief as the single source of truth. Do not ask me to repeat or re-enter these values, and do not introduce conflicting values elsewhere in the prompt.

Plan the video for the topic and audience in the production brief. Before producing media, recommend the best runtime. Base it on the complexity of the message, the audience's age, narration pace, the time needed to understand or follow each scene, and the emotional ending. Give a concise scene-by-scene timing plan. Keep the 60-second minimum and target 65–75 seconds of meaningful content. After generating the narration, compare its actual length with the plan and adjust scene holds or runtime so the video stays clear without padding.

Write natural, simple narration for each requested language. Keep the tone warm and unhurried. Adapt phrasing to each language instead of translating literally. For faith-related topics, do not invent religious quotations or attribute phrases to a source unless the wording is verified and the attribution is requested.

Plan narration and visuals together. Use Codex's built-in ImageGen tool to create original illustrations. Generate at least four distinct images for the video; four is a minimum, not a target or cap. Choose the final count from the topic, runtime, and scene plan, and add as many images as needed to show every meaningful action and story beat clearly. Use one distinct image for each meaningful action in a tutorial and each major beat in a story. Do not combine sequential actions into one confusing pose. Keep characters and art style consistent across scenes by using supplied or previously generated images as identity references. Make left and right directions clear from the character's perspective and consistent with the narration. Leave uncluttered space for the title and captions. Do not put words, logos, or watermarks inside the art. Use the illustrations as the main scenes; do not replace them with SVG drawings.

Animate images with slow, eased camera moves. Use subpixel transforms or oversampling to prevent crop rounding from causing visible vibration. Keep the camera stable when a smooth move is unavailable. Use brief, smooth crossfades between scenes, around 0.4–0.65 seconds when appropriate, and avoid abrupt cuts or repeated flashes. Review transitions at playback speed and shorten dissolves that obscure faces or actions. Keep each instructional image on screen while its narration is heard and leave time for viewers to follow the action. Match each image interval to its narration. Avoid movement that competes with faces, hands, or captions.

For TikTok versions, keep hooks, titles, captions, and end cards inside a platform-safe central area, away from top navigation, the right interaction rail, and bottom username/description/audio overlays. Use `examples/caelikids-tiktok-safe-zones.md` as the current Caeli Kids baseline, then inspect the live in-app preview because TikTok overlays can vary by device and app version. Apply the bottom-center logo placement described above and keep it clear of the caption panel. Keep TikTok-specific layout changes isolated from YouTube renders.

Generate word-timed karaoke captions from the finished narration. Align each word to when it is spoken; do not divide a sentence's duration evenly across its words. Use large, high-contrast text in a discreet caption panel. Center each caption block horizontally and vertically inside that panel, including cues that wrap to multiple lines. Keep captions clear of faces and important actions. Check every cue for fit; shorten or split an overlong phrase rather than letting it clip or suppress the caption track.

Use the music listed in the production brief, softly below narration with suitable fades. If no track is specified, search for a thematically relevant free track and verify permission for commercial use, editing and both platforms. Prefer a documented open license or an original recording of a verified traditional melody. Record the creator, source, license, attribution and any jurisdiction limits. Free download alone does not establish reuse rights. If a specified track is unavailable, tell me before substituting it. Check loudness and true peaks in the encoded final mix and keep speech clear. Aim for a comfortable level around -18 LUFS and a true peak near or below -1 dBTP.

Finish with the story’s emotional payoff and a short natural music fade. Keep the persistent brand layer visible through the last frame.

Deliver the files listed in the production brief. Credit the illustrations, music, and narration. Review every render at the opening, each major scene or instructional step, transitions, caption-heavy moments, and the closing card. Confirm dimensions, duration, audio, caption timing and placement, logo transparency and position, stable motion, and that inspection reports no rendering warnings. Check consecutive frames for jitter and review every transition at playback speed. Follow the publishing instruction in the production brief; do not upload or publish without explicit authorization.
```

## Production notes

- Always generate at least four distinct illustrations with Codex ImageGen. There is no maximum: choose more when the narration or scene plan needs them. Keep the minimum even for a simple topic, and give each distinct action its own clear image.
- Generate the narration before final caption timing. Check word timing against the spoken audio and inspect the longest cues in both languages. An overflowing caption cue can make the renderer hide the whole caption track.
- Center the actual caption block inside its panel for each cue. A fixed bottom alignment can leave short and multi-line cues visibly off-center.
- Keep the ending readable without covering faces. Avoid a long silent gap after the final narration.
- Keep each version rebuildable with its localized narration and captions, media, and `ASSET-CREDITS.md`. If uploading is explicitly requested, verify the connected destination account and set the YouTube audience accurately for children’s content. Use localized titles and descriptions. Confirm visibility and timing before publishing. For TikTok, confirm privacy, comments, music usage and AI labeling, prepare the exact video and caption drafts, and obtain approval before publishing. Check each platform’s final status and share available links. Avoid resubmitting videos that are still processing or already delivered. TikTok delivery can require finishing in the app; report missing links or unverified public visibility accurately.
- For TikTok, use the documented safe-zone baseline and recheck the in-app preview for UI collisions in every language.

## Review commands

Run each package's `inspect` command with `--fail-on warning`. Use a coarse interval to check layout and media errors, then inspect frames at meaningful scenes and transitions. Use `ffprobe` to confirm the planned duration, dimensions, frame rate, and audio in both MP4 files. Check that captions remain readable and centered in every requested language, especially the longest cues.
