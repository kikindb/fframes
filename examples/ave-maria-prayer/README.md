# Oración del Ave María

Video infantil vertical de 52 segundos (1080 × 1920, 30 fps). Incluye una introducción sencilla, el texto tradicional del Ave María, narración Kokoro en español, subtítulos karaoke palabra por palabra, tres ilustraciones originales con paneos y fundidos, música instrumental de Ave Maria y una tarjeta final animada de Caeli Kids.

La narración dura 45,55 segundos, incluidas las pausas. Los 6,45 segundos restantes permiten sostener la tarjeta final. La introducción ocupa los primeros 15 segundos; la escena de oración, del segundo 15 al 37; y la ilustración de cierre, del 37 al final.

## Archivos

- `out.mp4` — video H.264/AAC final.
- `media/scene-01-introduction.png`, `media/scene-02-prayer.png`, `media/scene-03-closing.png` — ilustraciones originales.
- `media/narration.wav` — narración española con la voz `em_santa`.
- `media/story-captions.json` — tiempos de subtítulos por palabra.
- `media/ave-maria.mp3` — música instrumental de JosepMonter, con licencia de Pixabay.
- `ASSET-CREDITS.md` — créditos y enlaces de licencia.

## Reconstrucción

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p ave-maria-prayer -- render
```
