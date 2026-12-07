"""Render localized covers and centered 4:3 profile-preview crops."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

PROJECT = Path(__file__).resolve().parents[1]
ART = PROJECT / "media" / "scene-01-hook.png"
FONT = PROJECT / "media" / "DMSans-Medium.ttf"
VERSIONS = {
    "es": ["¿UN BEBÉ DEL NILO", "EN UN PALACIO?"],
    "en": ["FROM THE NILE...", "TO A PALACE?"],
}

for locale, lines in VERSIONS.items():
    image = Image.open(ART).convert("RGB").resize((1080, 1920), Image.Resampling.LANCZOS)
    draw = ImageDraw.Draw(image, "RGBA")
    font = ImageFont.truetype(str(FONT), 58 if locale == "es" else 62)
    spacing = 14
    boxes = [draw.textbbox((0, 0), line, font=font, stroke_width=2) for line in lines]
    line_heights = [box[3] - box[1] for box in boxes]
    text_height = sum(line_heights) + spacing * (len(lines) - 1)
    max_width = max(box[2] - box[0] for box in boxes)
    center_x = 540
    y = 680 if locale == "es" else 690
    pad_x, pad_y = 34, 24
    draw.rounded_rectangle((center_x - max_width / 2 - pad_x, y - pad_y,
                            center_x + max_width / 2 + pad_x, y + text_height + pad_y),
                           radius=28, fill=(9, 21, 42, 218), outline=(255, 244, 223, 170), width=2)
    for line, box, height in zip(lines, boxes, line_heights):
        width = box[2] - box[0]
        draw.text((center_x - width / 2, y), line, font=font, fill=(255, 244, 223, 255),
                  stroke_width=2, stroke_fill=(9, 19, 38, 255))
        y += height + spacing
    image.save(PROJECT / f"cover-{locale}.png")
    # TikTok's 4:3 profile preview is approximated by a centered 1080x810 crop.
    image.crop((0, 555, 1080, 1365)).save(PROJECT / f"profile-preview-4x3-{locale}.png")
