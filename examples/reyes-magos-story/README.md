# Los Reyes Magos: una historia de Navidad

Video ilustrado vertical de 65 segundos (1080 × 1920, 30 fps), narrado en español y renderizado
con fframes, Skia y Metal. Incluye nueve ilustraciones originales, música y subtítulos karaoke
sincronizados palabra por palabra. La narración se inspira en Mateo 2:1–12 y distingue el relato
evangélico de la tradición de los tres Reyes Magos. El cierre presenta Caeli Kids e invita a dar me
gusta y suscribirse.

## Archivos

- `out.mp4`: video H.264/AAC renderizado.
- `assets/scene-contact-sheet.jpg`: vista previa de las nueve escenas.
- `src/lib.rs`: encuadre animado, títulos y subtítulos.
- `media/scene-*.jpg`: ilustraciones originales optimizadas para el video.
- `media/narration.wav`: narración en español generada localmente con Kokoro.
- `media/story-captions.json`: subtítulos con tiempos por palabra.
- `media/winter-lights.mp3`: pista instrumental cortada a 65 segundos; se regenera y queda fuera de Git.
- `scripts/generate-voice.py`, `scripts/generate-media.mjs`: regeneran la voz, los subtítulos y la música.

## Generar y renderizar

```sh
uv sync --locked
uv run scripts/generate-voice.py
node scripts/generate-media.mjs
cargo run --release -p reyes-magos-story -- render
```

El render escribe `out.mp4` en este directorio. Kokoro descarga el modelo y la voz la primera vez;
después la generación de voz puede ejecutarse localmente.

## Referencia del relato

Mateo 2:1–12 cuenta que los magos llegan de Oriente, preguntan por el niño, ofrecen oro, incienso
y mirra, y regresan por otro camino después de recibir un aviso en sueños. El pasaje no especifica
su número ni los llama reyes; la tradición los cuenta como tres por los regalos. [Leer Mateo 2:1–12](https://www.biblegateway.com/passage/?search=Matthew+2%3A1-12&version=NIV%3BNABRE).
