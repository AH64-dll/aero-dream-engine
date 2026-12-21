"""Measure verified standalone save/restore overhead, never model or GPU latency.
Each round is a fresh Linux player process with warm local file caches. Save is generated
once by ordinary game inputs at a real in-flight strike; do not time intentional play.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import time

ap=argparse.ArgumentParser(description=__doc__)
ap.add_argument('player', type=Path)
ap.add_argument('out', type=Path)
ap.add_argument('--rounds', type=int, default=100)
a=ap.parse_args()
assert 1 <= a.rounds <= 1000
exe=a.player.resolve()
out=a.out.resolve()
out.mkdir(parents=True, exist_ok=False)

def sha(b):
    return hashlib.sha256(b).hexdigest()

def invoke(*args, good=True):
    start=time.perf_counter_ns()
    x=subprocess.run([exe,'adventure-demo',*map(str,args)],check=False,capture_output=True,timeout=15)
    elapsed=(time.perf_counter_ns()-start)/1_000_000
    if (x.returncode==0) != good:
        raise AssertionError((x.returncode, x.stderr.decode(errors='replace')))
    return (json.loads(x.stdout) if good else x.stderr.decode(errors='replace')), elapsed

checkpoint=out/'checkpoint.json'
ordinary,_=invoke('--until',660,'--save',checkpoint)
checkpoint_bytes=checkpoint.read_bytes()
same,_=invoke('--load',checkpoint,'--until',660)
full,_=invoke()
continued,_=invoke('--load',checkpoint)
assert ordinary['final']==same['final']
assert full['final']==continued['final'] and full['final']['stamps']==1
malformed=out/'bad.json'
j=json.loads(checkpoint_bytes)
j['world'][0]^=1
malformed.write_text(json.dumps(j))
bad,_=invoke('--load',malformed,good=False)
assert 'corrupt' in bad or 'incompatible' in bad
assert checkpoint.read_bytes()==checkpoint_bytes
measurements=[]
with (out/'rounds.csv').open('w',newline='') as f:
    w=csv.writer(f)
    w.writerow(['round','checkpoint_restore_ms','control_fresh_process_ms','result','restored_state_sha256'])
    for i in range(a.rounds):
        # Counterbalance filesystem/scheduler order. Fresh control is not subtraction and not a save.
        restore=('--load',checkpoint,'--until',660)
        fresh=('--until',1)
        if i%2:
            control,control_ms=invoke(*fresh)
            restored,ms=invoke(*restore)
        else:
            restored,ms=invoke(*restore)
            control,control_ms=invoke(*fresh)
        assert control['final']['tick']==1 and restored==same, (i,restored)
        measurements.append((ms,control_ms))
        w.writerow([1+i,ms,control_ms,'verified',sha(json.dumps(restored,sort_keys=True).encode())])
def summary(seq):
    s=sorted(seq)
    def q(k):
        a=(len(s)-1)*k
        return s[int(a)]*(1-a%1)+s[min(len(s)-1,int(a)+1)]*(a%1)
    return {'p50':q(.50),'p95':q(.95),'p99':q(.99),'worst':s[-1]}
res={'binary_sha256':sha(exe.read_bytes()),'checkpoint_sha256':sha(checkpoint_bytes),
     'verified_rounds':len(measurements), 'scope':'fresh Linux process, warm local cache, parse/validate/restore/serialize through tick 660 with zero intentional input ticks after restore, not physical-device latency',
     'restore_ms':summary(x[0] for x in measurements),'control_boot_one_tick_ms':summary(x[1] for x in measurements),
     'target_ms':5000,'tamper_refused':True,'unchanged_source_checkpoint':True,
     'post_restore_verified_ending':continued['final']}
(out/'summary.json').write_text(json.dumps(res,indent=2)+'\n')
print(json.dumps(res))
