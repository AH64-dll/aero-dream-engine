#!/usr/bin/env python3
"""Independent, external tests of the *new game's* ordinary-input rehearsed campaign.
Variants change only a pre-recorded normal input trace. Diagnostics are read once the process finishes."""
import argparse,csv,hashlib,io,json,pathlib,subprocess,sys
ROOT=pathlib.Path(__file__).resolve().parents[2]
parser=argparse.ArgumentParser();parser.add_argument('exe',type=pathlib.Path);parser.add_argument('--out',required=True,type=pathlib.Path);args=parser.parse_args();exe=args.exe.resolve();out=args.out.resolve();out.mkdir(parents=True,exist_ok=False)
base=list(csv.DictReader((ROOT/'fixtures/gameplay/adventure/scripted-normal.csv').open()))
assert all(int(r['tick'])==i+1 for i,r in enumerate(base))
def case(name,seq,until=None):
    path=out/(name+'.csv')
    with path.open('w') as f:w=csv.DictWriter(f,seq[0].keys(),lineterminator='\n');w.writeheader();w.writerows(seq)
    cmd=[exe,'adventure-demo','--input',path,'--out',out/name]
    if until:cmd+=['--until',str(until)]
    p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=30);(out/(name+'.log')).write_text(p.stdout)
    assert p.returncode==0,(name,p.returncode,p.stdout[-300:])
    return json.loads((out/name/'events.json').read_text()),json.loads((out/name/'result.json').read_text())
def adjudicate(ev,seq,require_win=True):
    toys=['bell','kite','top','doll','moon'];areas=['deep-end','dream-lab','neighborhood','lullaby','arcade','broken-sky'];beacons=['green','blue','apricot']
    valves=set();mem=set();mask=set();ren=False;close=0;openings=0;last=(-1,-1);hp=30;verse=1;sw=None;hits=0;stamps=0;idx=0;arc=0;victory=False;used_swing=False;dflag=False;desk=False;flipped=False;remade=False;equipment=False
    seen=set()
    for e in ev:
        t=e['tick'];n=e['ordinal'];k=e['kind'];obj=e['subject'];v=e['value']
        assert (t,n)>last and n==(last[1]+1 if t==last[0] else 0),(t,n,last)
        last=(t,n);action=seq[t-1]['action'];seen.add(k)
        assert k not in ('forced','set_hp','teleport','force-win','admin-hit')
        if k=='valve':assert idx==0 and action=='interact' and obj not in valves;valves.add(obj);assert v==len(valves)
        if k=='unlock':assert idx==0 and len(valves)==3 and not dflag;dflag=True
        if k=='scatter':assert action=='interact' and idx==1;desk=True
        if k=='solid':assert idx==1 and desk and not remade;remade=True
        if k=='gravity':assert idx==1 and action=='interact';flipped=True
        if k=='memory':assert idx==2 and action=='interact' and obj not in mem;mem.add(obj);assert len(mem)==v
        if k=='equip':assert idx==2 and action=='interact' and len(mem)==6;equipment=True
        if k=='unmade':
            assert idx==3 and not ren and action=='tune' and obj in toys and obj not in mask;mask.add(obj);assert v==sum(1<<toys.index(x) for x in mask)
        if k in ('regather','closed'):mask.clear();close=0
        if k=='open':
            assert idx==3 and mask==set(toys) and action=='tune' and t>=close and v==(480,420,390)[verse-1];openings+=1;close=t+v
        if k=='swap':assert action=='swap' and idx==3;ren=obj=='ren'
        if k=='swing':assert ren and idx==3 and action=='attack';sw=t;used_swing=False
        if k=='hit':
            assert idx==3 and t<close and sw is not None and not used_swing and 5<=t-sw<8 and v==max(0,hp-4)
            hp=v;used_swing=True;hits+=1
        if k=='verse':
            assert idx==3 and ((verse==1 and hp<=20) or (verse==2 and hp<=10)) and v==verse+1;verse=v;close=0;mask.clear()
        if k=='defeated':assert idx==3 and hp==0 and openings==3 and hits==8;victory=True
        if k=='beacon':assert idx==4 and action=='interact' and obj==beacons[arc];arc+=1;assert v==arc
        if k=='stamp':assert idx==4 and arc==3 and not stamps;stamps+=1
        if k=='enter':
            assert action=='interact' and areas[idx+1]==obj
            proof=[dflag,desk and remade and flipped,len(mem)==6 and equipment,victory,stamps==1][idx];assert proof
            idx+=1
    if require_win:assert idx==5 and 'lookout' in seen and victory and stamps==1 and hp==0
    return dict(area=areas[idx],boss_hp=hp,verses=verse,openings=openings,hits=hits,memories=len(mem),valves=len(valves),stamps=stamps,victory=victory)
def without(rows,selector):
    return [dict(r,action='-' if selector(i,r) else r['action']) for i,r in enumerate(rows)]
norm,res=case('normal',base);pos=adjudicate(norm,base);assert res['final']['boss_hp']==0
# Published scripted boss route: original four targets receive repeated tune pulses, fifth once.
# Remove only #3's two first-verse tune pulses; observe through first attempted combo (before later verse).
tunes=[i for i,r in enumerate(base) if r['action']=='tune']; assert len(tunes)>=9
neg=without(base,lambda i,r:i in set(tunes[6:8]));ev,r=case('held-toy-three',neg,tunes[9]);n=adjudicate(ev,neg,False);assert n['openings']==n['hits']==0 and r['final']['boss_hp']==30 and r['final']['toy_mask']==23,(n,r['final'])
neg=without(base,lambda i,r:r['action']=='attack');ev,r=case('no-sword-input',neg);ns=adjudicate(ev,neg,False);assert ns['hits']==0 and not ns['victory'] and r['final']['boss_hp']==30
# Remove programmatically entered standalone actor-setter (not in the external action vocabulary).
bad=[dict(r) for r in base[:2]];bad[1]['action']='force_win';path=out/'forbidden.csv'
with path.open('w') as f:w=csv.DictWriter(f,bad[0].keys(),lineterminator='\n');w.writeheader();w.writerows(bad)
p=subprocess.run([exe,'adventure-demo','--input',path],capture_output=True,text=True,timeout=30);assert p.returncode!=0
summary={'status':'pass','origin':'separately executed authored standalone game','mode':'prescribed ordinary actions, not fresh-agent discovery','actual_executable_sha256':hashlib.sha256(exe.read_bytes()).hexdigest(),'normal':pos,'skip_toy_3':n,'no_attack':ns,'privileged_opcode_refused':p.returncode,'scope_limit':'events establish ordered attack/engine hit/HP. Independent collision pose telemetry and perceptual/art/hardware quality are separate, unmeasured.'};(out/'scores.json').write_text(json.dumps(summary,indent=2)+'\n');print(summary)
