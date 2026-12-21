"""Paired, prescribed ordinary controls, not fresh-agent study attempts or human approvals.
Uses separate Godot project + G project with opt-in rule adapter and the Rust standalone executable.
G edits a resource BEFORE launch; G+ and R receive a single bounded author edit before relevant interaction.
Every gameplay outcome must independently match expected events after ordinary input, with a comparison across processes."""
from pathlib import Path
import argparse,sys,subprocess,csv,json,os,hashlib
root=Path(__file__).resolve().parents[2]
def loadp(p):return json.loads(p.read_text())
def nondup(l):return list(dict.fromkeys(l))
def run(exe,out):
 out.mkdir(parents=True,exist_ok=False);base=loadp(root/'rules/adventure.v1.json');packet=list(csv.reader((root/'fixtures/gameplay/adventure/scripted-normal.csv').open()));head=packet.pop(0)
 def idle(n):return [[0,0,0,'-']for _ in range(n)]
 src=[[int(x)for x in r[1:4]]+[r[4]]for r in packet];ns=lambda t,k,v: (t,k,v)
 def valve(outer):
  route=[[1,0,0,'-']]*20+[[1 if i%2==0 else -1,1,0,'-']for i in range(50)]+[[0,-1,0,'-']]*(30 if outer else 25)
  return route+[[0,0,0,'interact']]
 coords=[(0,-3000),(2000,-2000),(0,-3000),(-2000,-2000)];x=z=0;order=[]
 for tx,tz in coords:
  order +=[[1 if tx>x else -1,0,0,'-']]*(abs(tx-x)//100)+[[0,1 if tz<z else -1,0,'-']]*(abs(tz-z)//100)+[[0,0,0,'interact']];x,z=tx,tz
 cases=[
 ('DE1-inner-old',valve(False),None,None,{'valve':[],'out-of-range':[(96,0)]}),
 ('DE1-inner-new',valve(False),95,('use_radius_mm',1200),{'valve':[(96,1)]}),
 ('DE1-outer-new',valve(True),95,('use_radius_mm',1200),{'valve':[],'out-of-range':[(101,0)]}),
 ('DE2',order,None,None,{'valve':[(31,1),(62,2),(124,3)],'unlock':[(124,3)]}),
 ('DE4-base',src[:137]+idle(14),None,None,{'enter':[(137,0)]}),
 ('DE4-new',src[:137]+[[0,0,0,'interact']]+idle(13),130,('exit_fade_ticks',12),{'fade':[(137,12)],'enter':[(149,0)]}),
 ('DL2-new',src[:231],150,('desk_delay_ticks',44),{'scatter':[(153,44)],'solid':[(229,1)]}),
 ('DL3-new',src[:245]+idle(5),240,('flip_delay_ticks',5),{'gather':[(245,5)],'gravity':[(250,-1)]}),
 ]
 results=[]
 for name,tape,tick,intervention,expected in cases:
  stage=out/name;stage.mkdir();route=stage/'input.csv'
  with route.open('w')as f:
   w=csv.writer(f,lineterminator='\n');w.writerow(head);w.writerows([[i,*v] for i,v in enumerate(tape,1)])
  mini=dict([intervention] if intervention else []);gops=[dict(before_tick=tick,expected_revision=1,edit=mini)] if mini else []
  (stage/'authored.json').write_text(json.dumps(mini));(stage/'ops.json').write_text(json.dumps(gops))
  vendor=[dict(before_tick=tick,expected_revision=1,rules={**base,**mini})] if mini else []
  (stage/'r-edits.json').write_text(json.dumps(vendor))
  def check(args,log):
   with (stage/log).open('w')as f:subprocess.run([str(v) for v in args],cwd=root,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=35)
  check([exe,'adventure-demo','--input',route,'--out',stage/'R']+(['--edits',stage/'r-edits.json'] if mini else []),'r.log')
  for arm,opt,path in [('G','--authored-rules',stage/'authored.json'),('G+','--author-edits',stage/'ops.json')]:
   check([sys.executable,'baselines/tooling/godot_adventure.py','--input',route,'--out',stage/arm,opt,path,'--compare-rust-events',stage/'R/events.json'],arm+'.log')
  data=loadp(stage/'R/events.json')
  for k,want in expected.items():
   got=[(e['tick'],e['value'])for e in data if e['kind']==k]
   if want!=got:raise ValueError((name,k,want,got))
  results.append(dict(name=name,total_ticks=len(tape),ordered_events=len(data),fields=mini,arms=['G','G+','R'],control_sha256=hashlib.sha256(route.read_bytes()).hexdigest(),status='three equal traces and independent event expectations met'))
 summary=dict(scope='headless three-arm prescribed controls; synthetic cases from new game only; not model timing, human, rendered equivalence, G4 evidence, or blind discovery.',cases=results,arm_versions={'R-binary':hashlib.sha256(exe.read_bytes()).hexdigest(),'G':subprocess.check_output(['godot','--version'],text=True).strip()})
 (out/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary))
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('exe',type=Path);p.add_argument('out',type=Path);a=p.parse_args();run(a.exe.resolve(),a.out.resolve())
