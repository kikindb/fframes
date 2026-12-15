"""Render four local MP4s with FFmpeg and Pillow. No publishing occurs."""
import concurrent.futures
import json
import math
import re
import struct
import subprocess
import wave
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
MEDIA = ROOT / "media"
WORK = ROOT / "production" / "v3"
OUT = ROOT / "outputs"
FPS = 30
TEMPO = 1.12
FONT = MEDIA / "DMSans-Medium.ttf"
SCENE_IDS = (1, 2, 3, 4, 5, 13, 6, 7, 8, 9, 14, 10, 11, 15, 12)


def run(args):
    subprocess.run([str(a) for a in args], check=True, stdout=subprocess.DEVNULL)

def prepare(locale):
    dest = WORK / locale
    dest.mkdir(parents=True, exist_ok=True)
    raw = (ROOT / "src" / f"generated_timing_{locale}.rs").read_text()
    starts = [float(x) for x in re.search(r"= \[([^]]+)\]", raw).group(1).split(",")]
    duration = float(re.search(r"DURATION: f32 = ([\d.]+)", raw).group(1)) / TEMPO
    starts = [x / TEMPO for x in starts]
    cues = json.loads((MEDIA / f"captions-{locale}.json").read_text())["cues"]
    for cue in cues:
        cue["start"] /= TEMPO
        cue["end"] /= TEMPO
        for word in cue["words"]:
            word["start"] /= TEMPO
            word["end"] /= TEMPO
    (dest / "captions.json").write_text(json.dumps({"cues": cues}, ensure_ascii=False, indent=2))
    run(["ffmpeg","-loglevel","error","-y","-i",MEDIA/f"narration-{locale}.wav","-af",f"atempo={TEMPO}","-ar","48000",dest/"narration.wav"])
    return dest, starts, duration, cues

def make_effects(starts, locale):
    # Original synthesized effects, kept well below the narration.
    import random
    rng = random.Random(42)
    rate = 48000
    length = starts[-1] + 6
    samples = [0.0] * int(rate * length)
    def add(t0, seconds, sound):
        offset = round(t0 * rate)
        for j in range(min(round(seconds * rate), len(samples) - offset)):
            samples[offset+j] += sound(j / rate)
    for t0 in (0.04, 0.31):
        add(t0, .12, lambda t: .22 * math.exp(-t*55) * (math.sin(2*math.pi*175*t) + .45*math.sin(2*math.pi*480*t) + .22*math.sin(2*math.pi*910*t)))
    for n in range(4):
        add(starts[4] + .15 + n*.32, .16, lambda t: .045*math.exp(-t*32)*(rng.uniform(-1,1)*.55+math.sin(2*math.pi*95*t)))
    add(starts[8], .65, lambda t: .025*math.sin(math.pi*t/.65)**2 * (math.sin(2*math.pi*(170*t+75*t*t)) + .35*rng.uniform(-1,1)))
    for freq in (880, 1320, 1760):
        add(starts[8]+.25, .8, lambda t, f=freq: .017*math.exp(-t*5)*math.sin(2*math.pi*f*t))
    path = WORK / locale / "effects.wav"
    with wave.open(str(path), "wb") as f:
        f.setparams((1,2,rate,0,"NONE","not compressed"))
        f.writeframes(b"".join(struct.pack("<h", max(-32767,min(32767,int(v*32767)))) for v in samples))
    return path

def base_scene(job):
    dest, i, frames = job
    output = dest / f"raw-{i+1:02}.mp4"
    if output.exists():
        return output
    src = MEDIA / f"scene-{SCENE_IDS[i]:02}.png"
    # Oversampling reduces integer crop rounding during the slow camera move.
    zoom = (f"scale=3240:5760:flags=lanczos,format=yuv444p,"
            f"zoompan=z='1.012+0.025*(1-cos(PI*on/{max(frames-1,1)}))/2':"
            "x='iw/2-iw/zoom/2':y='ih/2-ih/zoom/2':"
            f"d={frames}:s=1080x1920:fps=30,format=yuv420p")
    run(["ffmpeg","-loglevel","error","-y","-i",src,"-vf",zoom,
         "-frames:v",frames,"-an","-c:v","h264_videotoolbox","-b:v","16000k","-g","30",output])
    return output

def transition_scene(job):
    dest, i, frames = job
    output = dest / f"scene-{i+1:02}.mp4"
    if output.exists():
        return output
    raw = dest / f"raw-{i+1:02}.mp4"
    if i == 0:
        import shutil
        shutil.copyfile(raw, output)
        return output
    previous = dest / f"raw-{i:02}.mp4"
    still = dest / f"last-{i:02}.png"
    run(["ffmpeg","-loglevel","error","-y","-sseof","-0.04","-i",previous,
         "-frames:v","1",still])
    # Keep the previous scene's final composition as the outgoing layer.
    run(["ffmpeg","-loglevel","error","-y","-i",raw,"-loop","1","-framerate","30",
         "-t","0.70","-i",still,"-filter_complex_threads","2","-filter_complex",
         "[1:v]format=yuva420p,fade=t=out:st=0:d=0.65:alpha=1[old];"
         "[0:v][old]overlay=0:0:eof_action=pass:format=auto,format=yuv420p[v]",
         "-map","[v]","-frames:v",frames,"-an","-c:v","h264_videotoolbox",
         "-b:v","16000k","-g","30",output])
    return output

def wrap_words(words, font, width):
    lines, line = [], []
    for word in words:
        proposed = line + [word]
        if line and font.getlength(" ".join(w["text"] for w in proposed)) > width:
            lines.append(line)
            line = [word]
        else:
            line = proposed
    if line:
        lines.append(line)
    return lines

def overlay_image(path, words, active, platform, locale, hook):
    im = Image.new("RGBA",(1080,1920))
    d = ImageDraw.Draw(im)
    if hook:
        title = "¿QUIÉN TOCA LA PUERTA?" if locale == "es" else "WHO'S AT THE DOOR?"
        font = ImageFont.truetype(str(FONT), 50)
        cx, cy = (472, 470) if platform == "tiktok" else (540, 280)
        box = d.textbbox((0,0),title,font=font)
        w, h = box[2]-box[0], box[3]-box[1]
        d.rounded_rectangle((cx-w/2-28,cy-h/2-24,cx+w/2+28,cy+h/2+24),radius=24,fill=(9,21,42,220))
        d.text((cx,cy),title,font=font,anchor="mm",fill="#fff4df")
    if words:
        x,y,w,h = (42,1140,860,245) if platform == "tiktok" else (70,1350,940,270)
        d.rounded_rectangle((x,y,x+w,y+h),radius=30,fill=(9,21,42,185),outline=(255,244,223,75),width=2)
        font = ImageFont.truetype(str(FONT),48 if platform == "tiktok" else 52)
        lines = wrap_words(words,font,w-70)
        while len(lines)>2 and font.size>36:
            font = ImageFont.truetype(str(FONT),font.size-2)
            lines = wrap_words(words,font,w-70)
        line_height = font.size + 10
        for li,line in enumerate(lines):
            joined = " ".join(wd["text"] for wd in line)
            xx = x + (w-font.getlength(joined))/2
            yy = y+h/2-(len(lines)*line_height)/2+li*line_height
            for word in line:
                color = "#ffd37a" if word is active else "#fff4df"
                d.text((xx,yy),word["text"],font=font,fill=color,stroke_width=1,stroke_fill="#091326")
                xx += font.getlength(word["text"]+" ")
    im.save(path,compress_level=1)

def overlays(dest, starts, duration, cues, platform, locale):
    folder = dest / platform
    folder.mkdir(exist_ok=True)
    total = round(duration*FPS)
    # Quantize each spoken word boundary to the output frame grid.
    events = {0, total, min(total,round(starts[1]*FPS))}
    for cue in cues:
        for word in cue["words"]:
            events.add(max(0,min(total,round(word["start"]*FPS))))
            events.add(max(0,min(total,round(word["end"]*FPS))))
        events.add(max(0,min(total,round(cue["end"]*FPS))))
    events = sorted(events)
    manifest = ["ffconcat version 1.0"]
    for n,(a,b) in enumerate(zip(events,events[1:])):
        if b <= a:
            continue
        t = (a+.25)/FPS
        cue = next((c for c in cues if c["start"]<=t<c["end"]),None)
        words = cue["words"] if cue else []
        active = next((wd for wd in words if wd["start"]<=t<wd["end"]),None)
        path = folder / f"overlay-{n:04}.png"
        overlay_image(path,words,active,platform,locale,t<starts[1])
        manifest.extend([f"file '{path}'","option framerate 30",f"duration {(b-a)/FPS:.9f}"])
    manifest.extend([f"file '{path}'","option framerate 30"])
    file = folder / "overlay.ffconcat"
    file.write_text("\n".join(manifest)+"\n")
    return file

def export(locale, platform, dest, starts, duration, cues, knocks):
    overlay = overlays(dest,starts,duration,cues,platform,locale)
    base = dest/"base.ffconcat"
    frames = [round(t*FPS) for t in starts] + [round(duration*FPS)]
    lines = ["ffconcat version 1.0"]
    for i in range(len(SCENE_IDS)):
        clip = dest/f"scene-{i+1:02}.mp4"
        lines += [f"file '{clip}'"]
    base.write_text("\n".join(lines)+"\n")
    length = round(duration*FPS)/FPS
    outfile = OUT/f"{platform}-{locale}.mp4"
    # Mix the licensed music below the voice. The original knocks open the story.
    music = MEDIA / "camino-a-la-posada.mp3"
    music_filter = f"[3:a]volume=0.0794,afade=t=in:d=1.2,afade=t=out:st={length-1.5:.3f}:d=1.5[m];"
    logo_x, logo_y = 455, 1700
    mix = (f"[2:a]volume=1.0,afade=t=out:st={length-.45:.3f}:d=0.45[v];"
           + music_filter +
           "[4:a]volume=0.7[k];[v][m][k]amix=inputs=3:duration=first:normalize=0,volume=7dB,alimiter=limit=0.89:level=0:latency=1[a]")
    run(["ffmpeg","-loglevel","error","-y","-f","concat","-safe","0","-i",base,
         "-f","concat","-safe","0","-i",overlay,"-i",dest/"narration.wav",
         "-i",music,"-i",knocks,
         "-loop","1","-framerate","30","-i",MEDIA/"caeli-kids-logo.png",
         "-filter_complex_threads","2","-filter_complex",
         f"[0:v][1:v]overlay=0:0:format=auto:shortest=1[story];[5:v]scale=170:170,format=rgba,colorchannelmixer=aa=0.8[logo];[story][logo]overlay={logo_x}:{logo_y}:format=auto:shortest=1,format=yuv420p[vout];"+mix,
         "-map","[vout]","-map","[a]","-t",f"{length:.3f}","-r","30",
         "-c:v","h264_videotoolbox","-b:v","14000k","-c:a","aac","-b:a","192k",
         "-movflags","+faststart",outfile])
    print(f"Exported {outfile}",flush=True)

def main():
    WORK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(exist_ok=True)
    missing = [i for i in SCENE_IDS if not (MEDIA/f"scene-{i:02}.png").exists()]
    if missing:
        raise SystemExit(f"Missing illustrations: {missing}")
    languages = {locale:prepare(locale) for locale in ("es","en")}
    jobs = []
    for dest,starts,duration,cues in languages.values():
        boundaries = [round(t*FPS) for t in starts] + [round(duration*FPS)]
        jobs.extend((dest,i,boundaries[i+1]-boundaries[i]) for i in range(len(SCENE_IDS)))
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(base_scene,jobs))
        list(pool.map(transition_scene,jobs))
    for locale,(dest,starts,duration,cues) in languages.items():
        effects = make_effects(starts, locale)
        for platform in ("shorts","tiktok"):
            export(locale,platform,dest,starts,duration,cues,effects)

if __name__ == "__main__":
    main()
