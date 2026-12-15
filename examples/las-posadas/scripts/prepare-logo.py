"""Extract the circular Caeli Kids mark with a transparent exterior."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1]
source = Path(sys.argv[1]) if len(sys.argv) > 1 else root.parents[1] / "caelikids-site/public/images/caeli-kids-logo.webp"
image = Image.open(source).convert("RGBA").resize((2048, 2048), Image.Resampling.LANCZOS)
mask = Image.new("L", image.size)
ImageDraw.Draw(mask).ellipse((210, 210, 1838, 1838), fill=255)
image.putalpha(mask)
image = image.crop((200, 200, 1848, 1848)).resize((824, 824), Image.Resampling.LANCZOS)
image.save(root / "media/caeli-kids-logo.png")
