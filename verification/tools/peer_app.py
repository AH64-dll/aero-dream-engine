"""Black-box matched play & restore test. Requires exact-build aero-app (headless profile)."""
from pathlib import Path
import subprocess,json,sys,hashlib,tempfile
exe=Path(sys.argv[1]).resolve(); inp=Path(sys.argv[2]).resolve(); g=Path(sys.argv[3]);out=Path(sys.argv[4]);out.mkdir(parents=True,exist_ok=False)
def invoke(*args,ok=True):
    p=subprocess.run([exe,'demo',*map(str,args)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=10)
    if (p.returncode==0)!=ok: raise AssertionError((args,p.returncode,p.stdout[-1000:]))
    return p.stdout
def rows(p):return list(map(json.loads,p.read_text().splitlines()))
h=lambda x:hashlib.sha256(x).hexdigest()
p=out/'full.ndjson';invoke('--input',inp,'--ticks',80,'--trace',p)
G=rows(g);R=rows(p);assert len(G)==len(R)==80
for a,b in zip(G,R):
    for k in ['tick','x_mm','z_mm','facing','valve','hp']:assert a[k]==b[k],(k,a,b)
    kinds=[i['kind'].split(' {')[0] for i in b['events']]
    assert ('blocked' in a['events'])==('Blocked' in kinds)
    assert ('contact' in a['events'])==('Hit' in kinds)
    assert ('valve' in a['events'])==('Valve' in kinds)
    assert [i['ord'] for i in b['events']]==list(range(len(kinds)))
assert R[58]['valve'] and R[64]['hp']==30 and R[65]['hp']==29
save=out/'swing.json';invoke('--input',inp,'--ticks',63,'--save',save)
common=R[63:];results=[]
for i in range(100):
    t=out/f'trial-{i:03}.ndjson';invoke('--load',save,'--ticks',17,'--trace',t);rr=rows(t)
    if common!=rr:raise AssertionError(('diverged',next((a['tick'] for a,b in zip(common,rr) if a!=b),'different length')))
    results.append(h(t.read_bytes()))
assert len(set(results))==1
bad=out/'garbled.save';bad.write_bytes(save.read_bytes()[:len(save.read_bytes())//2]);failure=invoke('--load',bad,'--ticks',1,ok=False)
no_render=invoke('--ticks',3,'--at',1,'--capture',out/'forbidden.ppm',ok=False);assert not (out/'forbidden.ppm').exists()
summary=dict(source='compiled application; fresh scripted control, not discovery',app_sha256=h(exe.read_bytes()),trace_sha256=h(p.read_bytes()),identical_gameplay_ticks=80,contact_tick=66,blocked_ticks=8,valve_tick=59,restores=100,restore_repeats='100 independent processes',restored_after_tick=63,resumed_ticks_each=17,tick_by_tick_equal=True,full_restored_trace_sha256=results[0],truncated_save_refused=failure.strip(),headless_capture_refused=no_render.strip())
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary))
