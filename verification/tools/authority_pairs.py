#!/usr/bin/env python3
"""Independent real-process ordinary replay/restore controls. No player may consume these diagnostics."""
from pathlib import Path
import argparse, csv, hashlib, json, os, shutil, subprocess
ROOT=Path(__file__).resolve().parents[2]
SOURCE=ROOT/'fixtures/gameplay/adventure/scripted-normal.csv'
RULES=json.loads((ROOT/'rules/adventure.v1.json').read_text())
BASE=[tuple([int(x)for x in r[1:4]]+[r[4]])for r in list(csv.reader(SOURCE.open()))[1:]]
def dig(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def js(path,v):path.write_text(json.dumps(v,sort_keys=True)+'\n')
def rl(path):return [json.loads(l)for l in path.read_text().splitlines()]
def idle(n):return [(0,0,0,'-')]*n
def pulse(name):return [(0,0,0,name)]
def move(dx,dz):
 assert dx%100==dz%100==0
 return [((1 if dx>0 else -1),0,0,'-')]*(abs(dx)//100)+[(0,(1 if dz<0 else -1),0,'-')]*(abs(dz)//100)
def event_list(events,kind):return [(e['tick'],e['value'])for e in events if e['kind']==kind]
def expect_case(seq,tick,edit):return dict(seq=seq,when=tick,edit=edit)
def prepare(case,seq):
 p=case/'actions.csv'
 with p.open('w')as f:
  w=csv.writer(f,lineterminator='\n');w.writerow(['tick','side','forward','turn','action']);w.writerows([[i,*v] for i,v in enumerate(seq,1)])
 return p
def run(cmd,log,env=None,expect=0):
 with log.open('w')as f:
  q=subprocess.run([str(v)for v in cmd],cwd=ROOT,env=env,check=False,stdout=f,stderr=subprocess.STDOUT,timeout=40)
 if q.returncode!=expect:raise AssertionError((cmd,q.returncode,log.read_text()[-3500:]))
def setup_g(out,arm,auth,operations):
 out.mkdir();g=out/'game';shutil.copytree(ROOT/'baselines/godot-adventure',g)
 shutil.copy2(ROOT/'fixtures/gameplay/adventure/rooms.csv',g/'rooms.csv')
 for data in ('held-decor.json','scene-profile.json'):shutil.copy2(ROOT/'fixtures/content/src'/data,g/data)
 if auth:js(g/'authored-rules.json',auth)
 if arm=='G+':
  # Match the distinct local author adapter; this is not headless same-path G renamed.
  shutil.copy2(ROOT/'baselines/tooling/campaign_plus.gd',g/'campaign_plus.gd')
  js(g/'isolated-author-operations.json',operations)
  s=g/'world.tscn';s.write_text(s.read_text().replace('res://world.gd','res://campaign_plus.gd'))
 return g
def god(out,project,route,cut=None,load=None,saved=None,fail=False):
 out.mkdir()
 env={**os.environ,**{n:str(out/d)for n,d in [('HOME','home'),('XDG_CACHE_HOME','cache'),('XDG_CONFIG_HOME','config'),('XDG_DATA_HOME','data')]}}
 for n in ('HOME','XDG_CACHE_HOME','XDG_CONFIG_HOME','XDG_DATA_HOME'):Path(env[n]).mkdir()
 cmd=['godot','--path',project,'--fixed-fps','60','--headless','--audio-driver','Dummy','--',f'--input={route}',f'--trace={out/"events.ndjson"}',f'--result={out/"result.json"}',f'--proof-pose={out/"poses.ndjson"}']
 if cut:cmd+=[f'--proof-until={cut}']
 if load:cmd+=[f'--proof-resume={load}']
 if saved:cmd+=[f'--proof-save={saved}']
 run(cmd,out/'execution.log',env,4 if fail else 0)
 if fail:
  assert 'incompatible comparator checkpoint' in (out/'execution.log').read_text()
  assert not (out/'result.json').exists()
  return [],[]
 return rl(out/'events.ndjson'),rl(out/'poses.ndjson')
def branch(src,start=527,att=True):
 tape=list(BASE[:start]);x=z=0
 for i in range(5):
  nx=-2000+i*1000
  tape+=move(nx-x,-1600-z)+pulse('tune');x,z=nx,-1600
 opening=len(tape);end=opening+480;tape+=idle(480)
 for i in range(5):
  nx=-2000+i*1000;tape+=move(nx-x,0)+pulse('tune');x=nx
 next_open=len(tape);near=next_open+474-(1 if att else 0)
 tape+=pulse('swap')+move(-x,-4100-z)
 tape+=idle(near-6-len(tape))+pulse('attack')+idle(10)
 return tape,opening,end,next_open,near
def main():
 p=argparse.ArgumentParser();p.add_argument('app',type=Path);p.add_argument('pose',type=Path);p.add_argument('out',type=Path);a=p.parse_args();app=a.app.resolve();pose=a.pose.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
 basefade=BASE[:137]+pulse('interact')+idle(11)+move(200,0)
 desk=BASE[:231]+move(-1000,0)+idle(3)
 flip=BASE[:245]+pulse('interact')+idle(39)+move(300,0)
 lumen=BASE[:527];near=lumen+move(0,-4100)+idle(59);far=lumen+idle(100)
 launch=[]
 launch += [('DE4-restart',basefade,130,{'exit_fade_ticks':12},140,['G','G+','R']),('DL2-collider',desk,150,{'desk_delay_ticks':44},210,['G','G+','R']),('DL3-floor',flip,240,{'flip_delay_ticks':5},247,['G','G+','R'])]
 # DL1 specifies live-edit pinning, which G's prelaunch-only workflow cannot match.
 deck=BASE[:231]+move(0,700)+move(-1100,0)+pulse('interact')+idle(65)
 launch += [('DL1-pinned-scatter',deck,170,{'scatter_ticks':62},178,['G+','R']),('DL4-seeded-mid-scatter',BASE[:190],150,{'effect_seed':19873},166,['G','G+','R'])]
 launch += [('LU1-contact',near,520,{'slam_warn_tick':74,'slam_impact_tick':94},608,['G','G+','R']),('LU1-outside',far,520,{'slam_warn_tick':74,'slam_impact_tick':94},None,['G','G+','R'])]
 for inside in (True,False):
  t,beg,end,nex,hit=branch(BASE,att=inside)
  launch +=[(('LU3-last-tick' if inside else 'LU3-at-close'),t,end-5,{'open_ticks':[474,420,390]},end-2,['G+','R'])]
 death=lumen+move(0,-4100)+idle(240) # all three real attack cycles, no synthetic HP
 retry=len(death)+1
 progression=death+pulse('retry')+idle(9)+BASE[527:]
 launch += [('LU4-retry-resume',progression,retry-1,{'retry_delay_ticks':9},retry+3,['G','G+','R'])]
 summary=[]
 for name,seq,at,edit,cut,arms in launch:
  case=out/name;case.mkdir();route=prepare(case,seq);rules=case/'r-edits.json';js(rules,[dict(before_tick=at,expected_revision=1,rules=RULES|edit)])
  receipt=dict(id=name,engine_arms=arms,author_change=edit,authored_before_tick=at,cut=cut,rows=len(seq),input_digest=dig(route))
  def rr(path,cut=None,load=None,save=None):
   args=[app,'adventure-demo','--input',route,'--out',path]
   if cut and not load:args+=['--until',cut]
   if load:args+=['--load',load]
   if save:args+=['--save',save]
   # The edit is in the first half of every checkpoint case; no silent re-application after resume.
   if not load:args+=['--edits',rules]
   run(args,case/(path.name+'.log'))
   return json.loads((path/'events.json').read_text())
  reference=rr(case/'R')
  run([pose,route,rules],case/'rust-poses.ndjson')
  rust_poses=rl(case/'rust-poses.ndjson')
  screen=[]
  for arm in arms:
   if arm=='R':
    if cut:
     saved=case/'rust.save.json';pfx=rr(case/'R-prefix',cut=cut,save=saved);sfx=rr(case/'R-resume',cut=cut,load=saved);assert pfx+sfx==reference
    continue
   e=[dict(before_tick=at,expected_revision=1,edit=edit)]if arm=='G+'else []
   project=setup_g(case/arm,arm,edit if arm=='G'else{},e)
   events,poses=god(case/arm/'full',project,route)
   assert events==reference,(name,arm,'events',next(((i,g,r)for i,(g,r)in enumerate(zip(events,reference)) if g!=r),'length'), len(events),len(reference))
   assert poses==rust_poses,(name,arm,'poses',next(((i,g,r)for i,(g,r)in enumerate(zip(poses,rust_poses)) if g!=r),'length'),len(poses),len(rust_poses))
   if cut:
    saved=case/arm/'checkpoint.json';pfx,p1=god(case/arm/'prefix',project,route,cut=cut,saved=saved);sfx,p2=god(case/arm/'resumed',project,route,load=saved)
    assert pfx+sfx==events and p1+p2==poses,(name,arm,'restore mismatch')
    if name=='DE4-restart':
     tampered=case/arm/'tampered.json'; data=json.loads(saved.read_text());data['sha256']='0'*64;js(tampered,data)
     god(case/arm/'refused',project,route,load=tampered,fail=True)
   screen.append(dict(arm=arm,poses=len(poses),event_count=len(events),restored=bool(cut)))
  receipt['authoritative_observations']=screen
  receipt['events']=len(reference)
  receipt['checks']={}
  if name=='DE4-restart':
   assert event_list(reference,'fade')==[(137,12)] and event_list(reference,'enter')==[(149,0)] and rust_poses[-1]['drain_completed'] and rust_poses[-1]['x_mm']==200
  elif name=='DL2-collider':
   assert event_list(reference,'scatter')==[(153,44)]and event_list(reference,'solid')==[(229,1)]
   assert all(not v['desk_solid']for v in rust_poses[196:228]);assert rust_poses[-1]['desk_solid']
   assert rust_poses[-1]['x_mm']==900,(rust_poses[-1], [v['x_mm']for v in rust_poses[-15:]])
  elif name=='DL3-floor':
   assert event_list(reference,'gather')==[(245,5)]and event_list(reference,'gravity')==[(250,-1)]
   assert rust_poses[-1]['y_mm']==3200 and rust_poses[-1]['grounded'] and rust_poses[-1]['upside_down']
  elif name.startswith('DL1'):
   bursts=[e['tick']for e in reference if e['kind']=='scatter'];assert len(bursts)==2,bursts
   first,second=bursts
   assert [rust_poses[t-1]['scatter_age_ticks']for t in (first,first+49,first+50,second,second+61,second+62)]==[0,49,None,0,61,None]
   assert rust_poses[first-1]['scatter_duration_ticks']==50 and rust_poses[second-1]['scatter_duration_ticks']==62
  elif name.startswith('DL4'):
   assert rust_poses[165]['scatter_age_ticks']==13 and rust_poses[165]['scatter_seed']==19873+1664525
  elif name.startswith('LU1'):
   assert event_list(reference,'warn')==[(601,20)]
   assert event_list(reference,'hurt')==([(621,2)] if name.endswith('contact')else[])
  elif name.startswith('LU3'):
   assert event_list(reference,'open')==[(608,480),(1173,474)]
   assert event_list(reference,'hit')==([(1646,26)] if name.endswith('last-tick')else[])
   if name.endswith('at-close'):assert event_list(reference,'guard')==[(1647,0)]
  elif name.startswith('LU4'):
   assert event_list(reference,'down')==[(797,0)]and event_list(reference,'retry')==[(retry+9,3)]
   assert len(event_list(reference,'defeated'))==len(event_list(reference,'stamp'))==1 and rust_poses[-1]['stamps']==1
  receipt['checks']={'independent_expected_values':True,'full_event_and_pose_equivalence':True,'separate_process_save_and_resume':bool(cut)}
  summary.append(receipt);print(name,'PASS',screen,flush=True)
 js(out/'summary.json',{'kind':'prescribed technical trials only, not independent model work', 'scope':'G uses prelaunch authored data; LU3 G live edit not assessed, no parity claimed. Pose-only Rust auxiliary links real engine, native Rust app independently supplies events. No presumed pixels or human quality.', 'native_binary':dig(app),'rust_observer':dig(pose),'cases':summary})
if __name__=='__main__':main()
