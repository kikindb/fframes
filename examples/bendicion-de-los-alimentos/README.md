# Bendición de los Alimentos

Una oración infantil vertical de 47 segundos (1080 × 1920, 30 fps), narrada en español. Tres ilustraciones originales generadas con IA muestran a una familia que ora, comparte el pan y disfruta la comida; los fundidos y paneos suaves les dan movimiento de mini video. Incluye subtítulos karaoke palabra por palabra y una tarjeta final de Caeli Kids.

## Reconstrucción

```sh
uv sync --locked
uv run scripts/generate-voice.py
cargo run --release -p bendicion-de-los-alimentos -- render
```

El video renderizado está en `out.mp4`. La narración y los subtítulos se pueden regenerar con el script anterior.
