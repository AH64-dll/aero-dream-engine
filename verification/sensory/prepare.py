"""Create a participant-only artifact and separate private key. No web requests or telemetry."""
import argparse
import hashlib
import json
from pathlib import Path
import secrets
import shutil
import subprocess
import wave

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def stream(f):
    return json.loads(subprocess.check_output(["ffprobe","-v","error","-select_streams","v:0",
            "-show_streams","-of","json",str(f)]))["streams"][0]

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("raw", type=Path, help="Output directory of held-visual DIRECTORY SENSORY")
    p.add_argument("room", type=Path, help="New participant directory")
    p.add_argument("key", type=Path, help="New private evaluator-only JSON, outside participant directory")
    a=p.parse_args()
    if a.room.resolve() == a.raw.resolve() or a.room.resolve() in a.key.resolve().parents:
        p.error("Raw stimuli and answer key must stay outside the blind participant copy")
    proof = json.loads((a.raw/"SENSORY.json").read_text())
    assert proof.get("observed",{}).get("human_result",42) is None and not proof.get("failure")
    params = {}
    for ox in ("baseline","edited"):
        vs = a.raw/f"visual-{ox}.mp4"
        v = stream(vs)
        assert (v["width"],v["height"],v["avg_frame_rate"],v["nb_frames"]) == (960,540,"30/1","48")
        subprocess.run(["ffmpeg","-xerror","-v","error","-i",str(vs),"-an","-f","null","-"],check=True)
        with wave.open(str(a.raw/f"audio-{ox}.wav"),"rb") as w:
            assert (w.getnchannels(),w.getsampwidth(),w.getframerate(),w.getnframes()) == (1,2,48000,96000)
        params[ox] = {"visual":sha(vs),"audio":sha(a.raw/f"audio-{ox}.wav")}
    assert all(params["baseline"][k] != params["edited"][k] for k in ("visual","audio"))
    a.room.mkdir(parents=True, exist_ok=False)
    token = secrets.token_hex(8)
    key = {"session":token,"source_binary_sha256":proof.get("binary_sha256"),"samples":{},
        "human_observations":None,"scope":"R only; no matched Godot, human result, physical route or performance claim"}
    content = Path(__file__).with_name("START.html").read_text().replace("SESSION_TOKEN", token)
    (a.room/"START.html").write_text(content)
    for case,ext in (("visual","mp4"),("audio","wav")):
        variants=["baseline","edited"]
        if secrets.randbits(1):
            variants.reverse()
        key["samples"][case] = {}
        for label,variant in zip(("A","B"),variants):
            file=a.room/f"{case}-{label}.{ext}"
            shutil.copyfile(a.raw/f"{case}-{variant}.{ext}", file)
            key["samples"][case][label] = {"variant":variant,"sha256":sha(file)}
    # The answer is private until an independent viewer completes and saves their observations.
    with a.key.open("x",encoding="utf-8") as f:
        json.dump(key,f,indent=2); f.write("\n")
    a.key.chmod(0o600)
    print(f"Created a blind local review in {a.room}; send only that folder to the reviewer.")

if __name__=="__main__":
    main()
