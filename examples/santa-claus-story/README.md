# Santa Claus: una historia de Navidad

Video ilustrado vertical de 50 segundos (1080 × 1920, 30 fps), narrado en español y renderizado
con fframes, Skia y Metal. Los subtítulos son karaoke: cada palabra se resalta siguiendo la voz.
El relato presenta como leyenda los episodios tradicionales de San Nicolás y Santa Claus.
El cierre de cinco segundos presenta Caeli Kids e invita a dar me gusta y suscribirse.

## Archivos

- `out.mp4`: video H.264/AAC renderizado.
- `assets/scene-contact-sheet.jpg`: vista previa de las nueve escenas ilustradas.
- `src/lib.rs`: escenas, encuadre animado de las ilustraciones y subtítulos.
- `media/scene-*.jpg`: ilustraciones originales optimizadas para el video.
- `media/narration.wav`: voz narrativa en español generada localmente con Kokoro (`em_santa`).
- `media/story-captions.json`: subtítulos con tiempos por palabra.
- `media/winter-lights.mp3`: corte local de 50 segundos; se regenera y queda fuera de Git.
- `scripts/generate-voice.py`, `scripts/generate-media.mjs`: regeneran voz, subtítulos y corte musical.

Las ilustraciones se crearon para esta pieza con un estilo de cuento pintado unificado. Como
alternativa para una versión más lúdica, [Kenney Holiday Extras](https://kenney.nl/assets/holiday-extras)
ofrece un pack 2D gratuito CC0; los detalles están en `ASSET-CREDITS.md`.
Los subtítulos usan 58 px. La narración se normaliza a −18 LUFS y la música queda 5 dB por
debajo del nivel anterior.

## Generar y renderizar

```sh
uv sync --locked
node scripts/generate-media.mjs
cargo run --release -p santa-claus-story -- render
```

El render escribe `out.mp4` en este directorio. Kokoro descarga el modelo y la voz la primera vez
que se genera la narración; después puede ejecutarse localmente.

## Referencia cultural

La pieza distingue entre Nicolás de Mira como inspiración histórica y la evolución legendaria de
Santa Claus a través de Sinterklaas. Referencias: [HISTORY: Santa Claus, St. Nicholas and the
origins of the legend](https://www.history.com/articles/santa-claus) y
[Encyclopaedia Britannica: Saint Nicholas](https://www.britannica.com/biography/Saint-Nicholas).
