#!/usr/bin/env python3
"""Run the separate new G+ game with public actions and bounded author transactions. No sockets, no original project."""
import argparse, pathlib, shutil, tempfile, time, os, subprocess, json, hashlib, sys
root=pathlib.Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser();p.add_argument('--out',required=True,type=pathlib.Path);p.add_argument('--godot',default='godot');a=p.parse_args();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
def arm(role,callback):
    d=out/role;shutil.copytree(root/'baselines/godot-g',d);(d/'bridge').mkdir();b=d/'bridge';shutil.copy(root/'baselines/tooling/plus.gd',d/'plus.gd')
    sc=d/'lobby.tscn';sc.write_text(sc.read_text().replace('res://lobby.gd','res://plus.gd'))
    env=dict(os.environ,HOME=str(d/'home'),XDG_CACHE_HOME=str(d/'cache'),XDG_DATA_HOME=str(d/'data'),XDG_CONFIG_HOME=str(d/'cfg'))
    for x in ('HOME','XDG_CACHE_HOME','XDG_DATA_HOME','XDG_CONFIG_HOME'):pathlib.Path(env[x]).mkdir()
    cmd=[a.godot,'--headless','--fixed-fps','60','--audio-driver','Dummy','--path',str(d),'--','--bridge='+str(b),'--trace='+str(d/'events.ndjson')]
    if role=='author':cmd.append('--author')
    with (d/'stdout.log').open('w') as log:
        proc=subprocess.Popen(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
        def wait(path):
            end=time.monotonic()+6
            while time.monotonic()<end:
                if path.exists():return json.loads(path.read_text())
                if proc.poll() is not None:break
                time.sleep(.003)
            raise RuntimeError(str(path.name)+' missing: '+(d/'stdout.log').read_text()[-600:])
        try:
            initial=wait(b/'reply-0');assert initial['role']==role
            i=0
            def send(op,**args):
                nonlocal i
                i+=1;tmp=b/'staged.tmp';tmp.write_text(json.dumps(dict(id=i,op=op,**args)));tmp.rename(b/f'request-{i}');return wait(b/f'reply-{i}')
            callback(send);send('quit')
        finally:
            if proc.poll() is None:
                try:proc.wait(timeout=2)
                except subprocess.TimeoutExpired:proc.terminate();proc.wait()
        assert proc.returncode==0
    return [json.loads(l) for l in (d/'events.ndjson').read_text().splitlines()]
def act(s,op,**kw):
    v=s(op,**kw);assert v['status']=='ok',(op,v);return v
def controls(s):
    assert s('stage',base=1,fog_milli=60,strike_begin=7)['code']=='forbidden';assert s('capture')['code']=='no-render';assert s('step',ticks=61)['code']=='step-budget'
    act(s,'hold',key='forward',down=True);act(s,'step',ticks=18,pulse='interact');act(s,'hold',key='forward',down=False);act(s,'hold',key='right',down=True);act(s,'step',ticks=20);act(s,'hold',key='right',down=False);act(s,'hold',key='forward',down=True);act(s,'step',ticks=20);act(s,'hold',key='forward',down=False);act(s,'step',ticks=2,pulse='interact');act(s,'step',ticks=20,pulse='attack')
def edit(s):
    # Move directly onto the alternate route, then stage during attack, not before.
    act(s,'hold',key='right',down=True);act(s,'step',ticks=20);act(s,'hold',key='right',down=False);act(s,'hold',key='forward',down=True);act(s,'step',ticks=30);act(s,'hold',key='forward',down=False);act(s,'step',ticks=1,pulse='attack')
    assert s('stage',base=1,fog_milli=44,strike_begin=8)['code']=='invalid-field'
    assert s('stage',base=0,fog_milli=44,strike_begin=7)['code']=='stale-base'
    act(s,'stage',base=1,fog_milli=44,strike_begin=7);d=act(s,'apply',base=1);assert d['effective_before_tick']==52 and d['generation']==2
    assert s('apply',base=1)['code']=='stale-base'
    act(s,'step',ticks=25);act(s,'step',ticks=11,pulse='attack')
player=arm('player',controls);author=arm('author',edit)
events=lambda records,k:[r['tick'] for r in records if k in r['events']]
assert events(player,'damage')==[66] and events(player,'valve')==[59] and events(player,'blocked')==list(range(11,19))
assert events(author,'damage')==[56,84] and [r['hp'] for r in author[-1:]]==[28],(events(author,'damage'),author[-1])
summary=dict(status='pass',arm='G+',ordinary_gameplay_trace_sha256=hashlib.sha256((out/'player/events.ndjson').read_bytes()).hexdigest(),manual_baseline_tick66_hp=player[65]['hp'],pinned_old_impact=56,new_impact=84,issuer='separate role-bound processes',pixel_result='unassessed: headless',audio='unassessed: Dummy');(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(summary)
