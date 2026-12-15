"""Extract opening, story beats, reveal, long cues and ending for visual review."""
import concurrent.futures
import json
import re
import subprocess
from pathlib import Path
from PIL import Image,ImageDraw

root=Path(__file__).resolve().parents[1]
qc=root/"production"/"v3"/"qc"
qc.mkdir(parents=True,exist_ok=True)
def review(video):
    loc=video.stem[-2:]
    raw=(root/"src"/f"paced_timing_{loc}.rs").read_text()
    starts=[float(x) for x in re.search(r'= \[([^]]+)\]',raw).group(1).split(",")]
    duration=float(re.search(r'DURATION: f32 = ([\d.]+)',raw).group(1))
    cues=json.loads((root/"media"/f"captions-paced-{loc}.json").read_text())["cues"]
    longest=sorted(cues,key=lambda c:len(" ".join(w["text"] for w in c["words"])),reverse=True)[:2]
    times=[0]+[x+.65 for x in starts]+[starts[8]-1/30,duration-.1]+[(c["start"]+c["end"])/2 for c in longest]
    frames=sorted(set(max(0,round(t*30)) for t in times))
    folder=qc/video.stem;folder.mkdir(exist_ok=True)
    expr="+".join(f"eq(n\\,{n})" for n in frames)
    subprocess.run(["ffmpeg","-loglevel","error","-y","-i",str(video),"-vf",f"select={expr},scale=270:480",
                    "-fps_mode","vfr",str(folder/"frame-%02d.png")],check=True)
    imgs=sorted(folder.glob("frame-*.png"))
    sheet=Image.new("RGB",(1350,((len(imgs)+4)//5)*505),"#151515");d=ImageDraw.Draw(sheet)
    for i,img in enumerate(imgs):
        x=i%5*270;y=i//5*505
        sheet.paste(Image.open(img),(x,y));d.text((x+5,y+481),f"{frames[i]/30:.2f}s",fill="white")
    sheet.save(folder/"sheet.jpg",quality=90)
    print(video.name,len(imgs),flush=True)
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    list(pool.map(review,(root/"outputs").glob("*.mp4")))
