"""Apply the TikTok music window to existing video without re-encoding it."""
import re
import subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[1]
tempo=float(re.search(r'TEMPO = ([\d.]+)',(root/"scripts"/"render-exports.py").read_text()).group(1))
for locale in ("es","en"):
    raw=(root/"src"/f"generated_timing_{locale}.rs").read_text()
    duration=float(re.search(r'DURATION: f32 = ([\d.]+)',raw).group(1))/tempo
    length=round(duration*30)/30
    output=root/"outputs"/f"tiktok-{locale}.mp4"
    temp=output.with_suffix(".tmp.mp4")
    mix=(f"[1:a]volume=1.0,afade=t=out:st={length-.45:.3f}:d=0.45[v];"
         "[2:a]volume=0.0794[m];[3:a]volume=0.7[k];"
         "[v][m][k]amix=inputs=3:duration=first:normalize=0,alimiter=limit=0.95[a]")
    subprocess.run(["ffmpeg","-loglevel","error","-y","-i",str(output),
        "-i",str(root/"production"/"v2"/locale/"narration.wav"),
        "-i",str(root/"media"/f"music-tiktok-{locale}.wav"),
        "-i",str(root/"production"/"v2"/locale/"effects.wav"),
        "-filter_complex",mix,"-map","0:v:0","-map","[a]","-c:v","copy",
        "-c:a","aac","-b:a","192k","-t",f"{length:.3f}","-movflags","+faststart",str(temp)],check=True)
    temp.replace(output)
    print(output,flush=True)
