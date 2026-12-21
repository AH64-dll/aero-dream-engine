"""Measure editor operations with a game-state check after each change.

Reports client-observed wall time, including IPC, replay and validation.
Placement geometry is checked in the replay state. This is not render timing.
"""
import csv
import json
from pathlib import Path
import subprocess
import sys
import time

binary = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=False)
project = out / "project"
project.mkdir()
args = [binary, "--project", project]
results = []

def request(op, **fields):
    print(json.dumps(dict(op=op, **fields)), file=lab.stdin, flush=True)
    response = json.loads(lab.stdout.readline())
    if not response["ok"]:
        raise ValueError(response)
    return response

def start():
    return subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

def close():
    lab.stdin.close()
    assert lab.wait(timeout=10)==0
    lab.stdout.close()

def record(name, i, started, submitted, verified):
    results.append(dict(category=name, sample=i, commit_ms=(submitted-started)/1e6,
                        verify_ms=(verified-submitted)/1e6, total_ms=(verified-started)/1e6))

checks=[dict(kind="stamp",count=1),dict(kind="open",count=3)]
clock=time.perf_counter_ns
lab=start()
base=request("help")["revision"]
for i in range(101):
    warning=55 if i%2==0 else 65
    t=clock()
    base=request("trial",base=base,set=[dict(field="slam_warn_tick",value=warning)],
                 checks=checks,commit=True)["revision"]
    u=clock()
    first=request("events",kind="warn")["result"]["rows"][0]
    assert first["tick"]==527+warning and first["subject"]=="slam"
    record("rule-to-event",i,t,u,clock())
    z=-2700 if i%2==0 else -2300
    t=clock()
    base=request("trial",base=base,moves=[dict(id="bell",x_mm=-2000,z_mm=z)],
                 commit=True, checks=checks)["revision"]
    u=clock()
    frame=request("scene",at=560)["result"]
    assert next(o for o in frame["objects_mm"] if o["id"]=="bell")["center"][2]==z
    record("placement-to-scene",i,t,u,clock())
    close()
    t=clock()
    lab=start()
    info=request("help")
    assert info["revision"]==base
    u=clock()
    assert request("scene",at=560)["result"]==frame
    record("project-restart",i,t,u,clock())
close()
with (out/"samples.csv").open("w",newline="") as f:
    writer=csv.DictWriter(f,fieldnames=results[0])
    writer.writeheader()
    writer.writerows(results)
summary={}
for category in sorted({r["category"] for r in results}):
    samples=[r["total_ms"] for r in results if r["category"]==category]
    cold=samples.pop(0)
    samples.sort()
    assert len(samples)==100
    summary[category]=dict(first_ms=cold,count=len(samples),p50_ms=samples[49],
                           p95_ms=samples[94],p99_ms=samples[98],max_ms=samples[-1])
(out/"summary.json").write_text(json.dumps(summary,indent=2))
print(json.dumps(summary,indent=2))
