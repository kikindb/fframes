# El nacimiento de Jesús

Historia infantil ilustrada en español de **59,27 segundos**, narrada con la voz Kokoro `em_santa`. El montaje
usa nueve ilustraciones originales, subtítulos karaoke por palabra y la misma música del video
del Padre Nuestro: “Song of Kindness” de Diego Nava.

## Archivos

- `out.mp4`: video vertical H.264/AAC, 1080 × 1920, 30 fps.
- `media/illustrations/scene-*.png`: ilustraciones originales de alta calidad.
- `media/scene-*.jpg`: versiones optimizadas que usa el render.
- `media/narration.wav`: narración en español.
- `media/story-captions.json`: subtítulos palabra por palabra.
- `media/father-prayer.mp3`: la pista musical del video del Padre Nuestro.
- `ASSET-CREDITS.md`: créditos de ilustraciones, narración, música y referencia bíblica.
- `PRODUCTION-PLAN.md`: duración final y tiempos de cada escena.

## Reconstruir

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p nacimiento-jesus -- render
```

El render escribe `out.mp4` en este directorio. El cierre invita a dar me gusta y suscribirse a
Caeli Kids. No se publica ni se sube automáticamente.
