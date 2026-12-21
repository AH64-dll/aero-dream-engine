"""Freshly build provider crates; discover exact cargo artifact paths via JSON output, never arbitrary cached rlib."""
from pathlib import Path
import csv, json, os, subprocess, sys
root=Path(__file__).resolve().parents[2]; out=Path(sys.argv[1]).resolve(); g=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=False)
p=subprocess.run(['cargo','build','--offline','--locked','--message-format=json','-p','aero-contracts','-p','aero-simulation','-p','aero-presentation'],capture_output=True,text=True,cwd=root,check=True)
libs={};bundle=out/'peer-probe'
for line in p.stdout.splitlines():
    msg=json.loads(line)
    if msg.get('reason')=='compiler-artifact':
        for f in msg['filenames']:
            if f.endswith('.rlib'):libs[msg['target']['name']]=f
keys=['aero_contracts','aero_simulation','aero_presentation'];deps=Path(libs[keys[0]]).parent
args=['rustc','--edition','2021','-L','dependency='+str(deps),root/'verification/repros/peer_contracts.rs','-o',bundle]
for k in keys:args+=['--extern',k+'='+libs[k]]
subprocess.run(args,check=True)
r=subprocess.run([bundle,root/'scenarios/lobby-normal.tsv'],check=True,capture_output=True,text=True)
(out/'peer-tests.log').write_text(r.stderr);(out/'rust-trace.csv').write_text(r.stdout); print(r.stderr,end='')
godot=[json.loads(s) for s in g.read_text().splitlines()];rust=list(csv.DictReader(r.stdout.splitlines()));assert len(godot)==len(rust)==80
for a,b in zip(godot,rust):
    row=[a['tick'],a['x_mm'],a['z_mm'],a['valve'],a['hp'],'blocked' in a['events'],'contact' in a['events']]
    other=[int(b['tick']),int(b['x_mm']),int(b['z_mm']),b['valve']=='true',int(b['hp']),b['blocked']=='true',b['contact']=='true']
    if row!=other:raise AssertionError(f"first divergence Godot={row} R={other}")
print('Matched 80/80 prescribed 60 Hz ticks across two independent implementations: position, valve, HP, block and contact. Not visual, cost, fresh discovery, or G4 evidence.')
