#!/usr/bin/env python3
"""Independent normal-input baseline observer. Fresh process, project copy & caches each run."""
import argparse, json, os, pathlib, shutil, subprocess, sys, hashlib
root=pathlib.Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser();p.add_argument('--out',required=True,type=pathlib.Path);p.add_argument('--visible',action='store_true');p.add_argument('--godot',default='godot');args=p.parse_args()
out=args.out.resolve();out.mkdir(parents=True,exist_ok=False);project=out/'project';shutil.copytree(root/'baselines/godot-g',project)
env=dict(os.environ,HOME=str(out/'home'),XDG_CACHE_HOME=str(out/'cache'),XDG_DATA_HOME=str(out/'data'),XDG_CONFIG_HOME=str(out/'config'),GODOT_SILENCE_ROOT_WARNING='1')
for k in ('HOME','XDG_CACHE_HOME','XDG_DATA_HOME','XDG_CONFIG_HOME'):pathlib.Path(env[k]).mkdir(parents=True,exist_ok=True)
def digest(f):return hashlib.sha256(pathlib.Path(f).read_bytes()).hexdigest()
def version():return subprocess.check_output([args.godot,'--version'],text=True,env=env).strip()
inp=root/'scenarios/lobby-normal.tsv';trace=out/'trace.ndjson';cmd=[args.godot,'--path',str(project),'--fixed-fps','60','--audio-driver','Dummy']
if not args.visible:cmd.append('--headless')
cmd+=['--','--input='+str(inp),'--trace='+str(trace),'--stop=80']
if args.visible:cmd+=['--capture-tick=67','--capture='+str(out/'capture.png')]
snap={'arm':'G','scope':'new diagnostic game; prescribed normal-key regression, not discovery','godot':version(),'engine_binary_sha256':digest(shutil.which(args.godot)),'scene':{f.name:digest(f) for f in project.iterdir() if f.is_file()},'inputs_sha256':digest(inp),'mode':'onscreen' if args.visible else 'headless','sound':'not-assessed (Dummy)','command':cmd}
try:
    run=subprocess.run(cmd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=20);(out/'stdout.log').write_text(run.stdout);snap['returncode']=run.returncode
    assert run.returncode==0
    rows=[json.loads(x) for x in trace.read_text().splitlines()];by={r['tick']:r for r in rows}
    assert len(rows)==80 and set(by)==set(range(1,81))
    expected={1:(0,-100,'interact-rejected'),18:(0,-1000,'blocked'),38:(2000,-1000,''),58:(2000,-3000,''),59:(2000,-3000,'valve'),61:(2000,-3000,'attack'),66:(2000,-3000,'contact')}
    for t,(x,z,event) in expected.items():
        r=by[t];assert (r['x_mm'],r['z_mm'])==(x,z),(t,r)
        assert not event or event in r['events'],(t,r)
    assert sum('damage' in r['events'] for r in rows)==1 and sum('valve' in r['events'] for r in rows)==1
    assert by[65]['hp']==30 and by[66]['hp']==29 and by[80]['hp']==29 and by[80]['valve']
    if args.visible:assert (out/'capture.png').stat().st_size>100
    snap.update(status='pass',blocked_ticks=sum('blocked' in r['events'] for r in rows),valve_tick=59,impact_tick=66,trace_sha256=digest(trace),capture_sha256=digest(out/'capture.png') if args.visible else None)
except Exception as e:
    if isinstance(e,subprocess.TimeoutExpired): (out/'stdout.log').write_text((e.stdout or b'').decode(errors='replace'))
    snap.update(status='fail',error=f'{type(e).__name__}: {e}')
(out/'receipt.json').write_text(json.dumps(snap,indent=2)+'\n');print(json.dumps(snap,indent=2));sys.exit(0 if snap['status']=='pass' else 1)
