"""Prepare a 55-second licensed music bed with a quiet storytelling break."""
import re
import subprocess
from pathlib import Path

root=Path(__file__).resolve().parents[1]
tempo=float(re.search(r'TEMPO = ([\d.]+)',(root/"scripts"/"render-exports.py").read_text()).group(1))
for locale in ("es","en"):
    raw=(root/"src"/f"generated_timing_{locale}.rs").read_text()
    duration=float(re.search(r'DURATION: f32 = ([\d.]+)',raw).group(1))/tempo
    length=round(duration*30)/30
    delay=round((length-17)*1000)
    graph=("[0:a]asplit=2[a][b];"
           "[a]atrim=duration=38,asetpts=PTS-STARTPTS,afade=t=in:d=1.2,afade=t=out:st=36.8:d=1.2[a1];"
           f"[b]atrim=start=38:duration=17,asetpts=PTS-STARTPTS,afade=t=in:d=1.2,afade=t=out:st=15.5:d=1.5,adelay={delay}:all=1[b1];"
           "[a1][b1]amix=inputs=2:duration=longest:normalize=0[out]")
    subprocess.run(["ffmpeg","-loglevel","error","-y","-i",str(root/"media"/"father-prayer.mp3"),
                    "-filter_complex",graph,"-map","[out]","-t",f"{length:.3f}","-ar","48000",
                    str(root/"media"/f"music-tiktok-{locale}.wav")],check=True)
