"""Exercise the real line protocol across competing processes and restarts."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

binary = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    args = [binary, "--project", root]
    def open_lab():
        return subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    def ask(proc, op, ok=True, **fields):
        print(json.dumps(dict(op=op, **fields)), file=proc.stdin, flush=True)
        response = json.loads(proc.stdout.readline())
        assert response["ok"] is ok, response
        return response
    def close(proc):
        proc.stdin.close()
        assert proc.wait(timeout=10)==0
    first=open_lab()
    initial=ask(first,"scene",at=560)
    second=open_lab()
    assert ask(second,"scene",at=560)==initial
    check=[dict(kind="stamp",count=1),dict(kind="open",count=3)]
    def move(x,z):
        return [dict(id="bell",x_mm=x,z_mm=z,snap_mm=100)]
    def trial(p,base,moves,ok=True,commit=True):
        return ask(p,"trial",ok,base=base,moves=moves,commit=commit,checks=check)
    assert "overlaps kite" in trial(first,1,move(-1000,-2400),False)["error"]
    assert "unknown object" in trial(first,1,[dict(id="ghost",x_mm=0,z_mm=0)],False)["error"]
    assert trial(first,1,move(-3700,-1200),False)["revision"]==1
    dry=trial(first,1,move(-2040,-2650),commit=False)
    assert dry["revision"]==1
    saved=trial(first,1,move(-2040,-2650))
    assert saved["revision"]==2
    assert saved["result"]["candidate"]==dry["result"]["candidate"]
    assert "lullaby-heart" in dry["result"]["affected_objects"]
    deps=ask(first,"deps",id="bell")["result"]["objects"]
    assert deps and "lullaby-heart" in deps[0]["affects"]
    ask(first,"deps",False,id="does-not-exist")
    assert trial(second,1,move(-2000,-2500),False)["error"].startswith("stale-project")
    assert ask(second,"rules")["revision"]==1
    close(second)
    edited=ask(first,"scene",at=560)["result"]
    assert edited["objects_mm"][0]["center"]==[-2000,500,-2700]
    assert ask(first,"bookmark",base=2,name="First verse",at=560)["revision"]==3
    close(first)
    third=open_lab()
    assert ask(third,"scene",at=560)["result"]==edited
    assert ask(third,"bookmarks")["result"]=={"First verse":560}
    assert ask(third,"undo",base=3)["revision"]==4
    assert ask(third,"scene",at=560)["result"]==initial["result"]
    close(third)
    fourth=open_lab()
    assert ask(fourth,"redo",base=4)["revision"]==5
    assert ask(fourth,"scene",at=560)["result"]==edited
    assert ask(fourth,"verify",checks=check)["result"]["uninterrupted_matches"]
    if "--frames" in sys.argv:
        def frame(before):
            result=ask(fourth,"frame",at=560,pixels=True,before=before)["result"]
            img=bytes.fromhex(result["ppm_hex"])
            assert img.startswith(b"P6\n640 360\n255\n") and len(img)==640*360*3+15
            return result["rule"],img
        a,b=frame(True),frame(False)
        assert a[0]!=b[0] and a[1]!=b[1]
        assert b==frame(False)
    close(fourth)
    files=sorted(root.glob("revision-*.json"))
    assert len(files)==5
    # Temporary files left by interrupted publication have no effect.
    (root/".aero-save-partial").write_text("truncated")
    fifth=open_lab()
    assert ask(fifth,"help")["revision"]==5
    close(fifth)
    changed=root/"other.csv"
    changed.write_text("tick,side,forward,turn,action\n1,0,0,0,-\n")
    refused=subprocess.run([*args,changed],capture_output=True,text=True,input="")
    assert refused.returncode and "same input" in refused.stderr,refused
    damaged=json.loads(files[-1].read_text())
    damaged["project"]["bookmarks"]["First verse"]=42
    files[-1].write_text(json.dumps(damaged))
    refused=subprocess.run(args,capture_output=True,text=True,input="")
    assert refused.returncode and "checksum" in refused.stderr,refused
    print("PASS placement checks, dry run, competing writers, restart, bookmarks, undo/redo, replay, route identity, corruption")
