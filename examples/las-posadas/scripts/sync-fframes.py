"""Update the fframes preview media and timing after a voice or tempo change."""
import json
import re
import shutil
import subprocess
from pathlib import Path

root=Path(__file__).resolve().parents[1]
tempo=float(re.search(r'TEMPO = ([\d.]+)',(root/"scripts"/"render-exports.py").read_text()).group(1))
for locale in ("es","en"):
    raw=(root/"src"/f"generated_timing_{locale}.rs").read_text()
    starts=[float(x)/tempo for x in re.search(r'= \[([^]]+)\]',raw).group(1).split(",")]
    duration=float(re.search(r'DURATION: f32 = ([\d.]+)',raw).group(1))/tempo
    cues=json.loads((root/"media"/f"captions-{locale}.json").read_text())
    for cue in cues["cues"]:
        for item in [cue,*cue["words"]]:
            item["start"]/=tempo
            item["end"]/=tempo
    (root/"media"/f"captions-paced-{locale}.json").write_text(json.dumps(cues,ensure_ascii=False,indent=2))
    subprocess.run(["ffmpeg","-loglevel","error","-y","-i",str(root/"media"/f"narration-{locale}.wav"),
                    "-af",f"atempo={tempo}","-ar","48000",str(root/"media"/f"narration-paced-{locale}.wav")],check=True)
    values=", ".join(f"{v:.6f}" for v in starts)
    (root/"src"/f"paced_timing_{locale}.rs").write_text(
        f"pub const SCENE_STARTS: [f32; {len(starts)}] = [{values}];\npub const DURATION: f32 = {duration:.6f};\n")
