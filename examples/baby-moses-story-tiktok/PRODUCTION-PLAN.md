# Production plan

## Runtime recommendation and measured result

Recommended range: about 65 seconds. The story has ten distinct illustrated beats plus a short hook and localized follow invitation. At the real unhurried TTS pace, the final versions run 65.17 seconds in Spanish and 65.43 seconds in American English, including 0.5-second sentence intervals and a 3.4-second readable end-card hold. The duration clears TikTok Creator Rewards' published “longer than one minute” video-length condition; it does not establish account or video eligibility.

## Scene timing

Exact starts are stored in `src/generated_timing_es.rs` and `src/generated_timing_en.rs`; image intervals follow the final narration, not a fixed template:

1. Hook — floating basket question.
2. Moses is born and loved by his family.
3. Pharaoh's order is explained.
4. Mother hides and protects him.
5. Mother prepares a reed basket.
6. She places the basket among Nile reeds.
7. Miriam watches nearby.
8. Pharaoh's daughter discovers Moses.
9. Miriam helps reunite baby and mother.
10. Moses grows and goes to live in the palace.
11. Localized invitation and end card.

## Safe areas and animation

The hook, headline, important actions, and captions stay inside the project safe bounds in `examples/caelikids-tiktok-safe-zones.md`. Caption panel is x=42..902, y=1135..1385; title sits around y=398..500 and is horizontally centered at x=470. Motion is limited to a subtle image drift/zoom and 0.45-second dissolves.

The covers place the localized hook in the central 4:3 profile crop and include exported crop previews for review.
