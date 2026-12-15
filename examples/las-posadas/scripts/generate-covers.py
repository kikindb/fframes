"""Create branded platform covers and centered TikTok profile previews."""
import runpy
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT=Path(__file__).resolve().parents[1]
MEDIA=ROOT/"media"
mark=Image.open(MEDIA/"caeli-kids-logo.png").convert("RGBA").resize((170,170),Image.Resampling.LANCZOS)
mark.putalpha(mark.getchannel("A").point(lambda a: round(a*.8)))
font=ImageFont.truetype(str(MEDIA/"DMSans-Medium.ttf"),58)
titles={"es":["¿QUIÉN TOCA","LA PUERTA?"],"en":["WHO’S AT","THE DOOR?"]}
covers=ROOT/"covers";covers.mkdir(exist_ok=True)
for locale,lines in titles.items():
    for platform in ("shorts","tiktok"):
        image=Image.open(MEDIA/"scene-01.png").convert("RGBA").resize((1080,1920),Image.Resampling.LANCZOS)
        draw=ImageDraw.Draw(image)
        cx=472 if platform=="tiktok" else 540
        cy=870
        width=max(font.getlength(line) for line in lines)+64
        draw.rounded_rectangle((cx-width/2,cy-84,cx+width/2,cy+84),radius=25,fill=(9,21,42,220),outline=(255,244,223,100),width=2)
        for i,line in enumerate(lines):
            draw.text((cx,cy-36+i*72),line,font=font,anchor="mm",fill="#fff4df")
        # Keep the mark within the centered 4:3 profile crop.
        image.alpha_composite(mark,(455,1150))
        rgb=image.convert("RGB")
        rgb.save(covers/f"{platform}-{locale}.png")
        if platform=="tiktok":
            rgb.save(ROOT/f"cover-{locale}.png")
            rgb.crop((0,555,1080,1365)).save(ROOT/f"profile-preview-4x3-{locale}.png")
