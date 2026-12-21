"""Additional shared, independently checked player branches for the same frozen G/G+/R code.
For NB1 only, Godot authors author the neutral room resource before launch, while Rust uses its declared rule field.
No full-task durations, hidden oracles for the player, images, human or model scores from these tests."""
from pathlib import Path
import argparse,csv,json,shutil,sys,os,subprocess,hashlib
P=argparse.ArgumentParser(description=__doc__);P.add_argument('engine_tree',type=Path);P.add_argument('rust_dev',type=Path);P.add_argument('out',type=Path);a=P.parse_args()
root=a.engine_tree.resolve();exe=a.rust_dev.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
allrows=list(csv.reader((root/'fixtures/gameplay/adventure/scripted-normal.csv').open()));head=allrows.pop(0);base=[[int(n)for n in r[1:4]]+[r[4]]for r in allrows]
def cp(x):return json.loads(json.dumps(x))
class Tape:
 def __init__(self,until):self.t=cp(base[:until]);self.x=self.z=0
 def step(self,act='-',side=0,fw=0,n=1):self.t.extend([[side,fw,0,act] for _ in range(n)])
 def walk(self,x,z):
  self.step(side=1 if x>self.x else -1,n=abs(x-self.x)//100);self.step(fw=1 if z<self.z else -1,n=abs(z-self.z)//100);self.x,self.z=x,z
 def use(self,x,z):self.walk(x,z);self.step('interact')
 def tune(self,index):self.walk(-2000+index*1000,-1600);self.step('tune')
def tail(d,start):return [e for e in d if e['tick']>start]
def vals(e,k):return [v['value'] for v in e if v['kind']==k]
def objs(e,k):return [v['subject'] for v in e if v['kind']==k]
def ticks(e,k):return [v['tick'] for v in e if v['kind']==k]
cases=[]
for name,expire in [('LU2-last-missing',False),('LU2-after-regather',True)]:
 t=Tape(527)
 for i in [0,1,2,2,4]:t.tune(i)
 if expire:t.step(n=301)
 t.tune(3)
 cases.append((name,t.t,{},lambda e,rv,g,expire=expire: vals(tail(e,527),'unmade')==([1,3,7,23,8] if expire else [1,3,7,23,31]) and len(vals(tail(e,527),'open'))==(0 if expire else 1) and rv['boss_hp']==30 and not vals(tail(e,527),'hit')))
t=Tape(322);t.use(-2000,-1800);t.use(-1000,-1800);t.step('interact')
for x,z in [(0,-1800),(2000,-1800),(2000,-3500),(0,-3500),(-2000,-3500)]:t.use(x,z)
cases.append(('NB1-moved-and-repeat',t.t,{'first_memory_x_offset_mm':1000},lambda e,rv,g: objs(tail(e,322),'memory')==['amber-memory','river-memory','park-memory','rain-memory','porch-memory','evening-memory'] and vals(tail(e,322),'memory')==list(range(1,7)) and ticks(tail(e,322),'out-of-range')==[361] and len(vals(tail(e,322),'audio'))==1))
t=Tape(322);t.use(-2700,-5000);t.step(side=1,n=12);t.step('interact');t.walk(-2300,-5000)
cases.append(('NB2-seat-lock-stand-base',t.t,{},lambda e,rv,g: len(vals(e,'seat'))==1 and len(vals(e,'stand'))==1 and rv['x_mm']==g['x_mm']==-2300 and rv['z_mm']==g['z_mm']==-5000 and not rv['seated']))
t=Tape(527);t.walk(0,-4400);t.step(n=797-len(t.t));t.step('retry');t.step(n=3)
cases.append(('LU4-ordinary-defeat-retry-base',t.t,{},lambda e,rv,g: vals(e,'hurt')==[2,1,0] and ticks(e,'down')==[797] and ticks(e,'retry')==[798] and rv['hp']==g['hp']==3 and rv['boss_hp']==30 and not vals(e,'stamp')))
t=Tape(1141);t.use(1600,-3200);t.use(-1800,-1900);t.step(n=242);t.use(1500,-5200)
cases.append(('mini-wrong-order-timeout-no-stamp',t.t,{},lambda e,rv,g: objs(e,'beacon')==['green'] and len(vals(e,'timeout'))==1 and not vals(e,'stamp') and rv['area']==g['area']=='arcade'))
pool=[[int(v)for v in r[1:4]]+[r[4]]for r in list(csv.reader((root/'fixtures/gameplay/adventure/pool-normal.csv').open()))[1:]]
cases.append(('water-player-eye',pool,{},lambda e,rv,g:ticks(e,'submerge')==[62] and ticks(e,'surface')==[89] and vals(e,'submerge')==[-320] and vals(e,'surface')==[-210]))
summary=[]
for name,tape,edit,judge in cases:
 d=out/name;d.mkdir();tp=d/'controls.csv'
 with tp.open('w')as f:w=csv.writer(f,lineterminator='\n');w.writerow(head);w.writerows([[i,*v]for i,v in enumerate(tape,1)])
 prior=root;rulefile=[]
 if edit:
  prior=d/'prior-to-launch-godot';(prior/'baselines').mkdir(parents=True);shutil.copytree(root/'baselines/godot-adventure',prior/'baselines/godot-adventure');shutil.copytree(root/'baselines/tooling',prior/'baselines/tooling')
  geom=prior/'fixtures/gameplay/adventure/rooms.csv';geom.parent.mkdir(parents=True);s=(root/'fixtures/gameplay/adventure/rooms.csv').read_text();s0='amber-memory,memory,-2000';assert s.count(s0)==1;geom.write_text(s.replace(s0,'amber-memory,memory,-1000'));assert geom.read_text()!=s
  content=prior/'fixtures/content/src'
  if (root/'fixtures/content/src/held-decor.json').exists():
   content.mkdir(parents=True,exist_ok=True)
   for name in ('scene-profile.json','held-decor.json'):
    shutil.copyfile(root/'fixtures/content/src'/name,content/name)
  rules=json.loads((root/'rules/adventure.v1.json').read_text());r_edit=d/'trusted-rules.json';r_edit.write_text(json.dumps([dict(before_tick=323,expected_revision=1,rules={**rules,**edit})]));rulefile=['--edits',r_edit]
 def run(cmd,log,ok=True):
  with (d/log).open('w')as f:q=subprocess.run(list(map(str,cmd)),cwd=root,stdout=f,stderr=subprocess.STDOUT,timeout=45)
  if (q.returncode==0)!=ok:raise RuntimeError((name,log,(d/log).read_text()[-700:]))
 run([exe,'adventure-demo','--input',tp,'--out',d/'R',*rulefile],'R.log')
 ops=d/'noop-author.json';ops.write_text('[]')
 for arm,extra in [('G',[]),('G+',['--author-edits',ops])]:
  run([sys.executable,prior/'baselines/tooling/godot_adventure.py','--input',tp,'--out',d/arm,*extra],'run'+arm+'.log')
 e=json.loads((d/'R/events.json').read_text());rv=json.loads((d/'R/result.json').read_text())['final']
 obs={}
 for arm in ['G','G+']:
  ge=[json.loads(x)for x in (d/arm/'events.ndjson').read_text().splitlines()];g=json.loads((d/arm/'result.json').read_text())
  same=ge==e;meet=judge(e,rv,g);diff=next(((x,y)for x,y in zip(e,ge) if x!=y),None)
  obs[arm]={'entire_trace_equal':same,'separate_oracle':bool(meet),'first_difference':diff,'records':len(ge)}
 summary.append(dict(case=name,comparison=obs,expected_rows=len(e),status='pass' if all(v['entire_trace_equal'] and v['separate_oracle']for v in obs.values()) else 'fail',rust_author_edit=edit,controls=hashlib.sha256(tp.read_bytes()).hexdigest()))
print(json.dumps(summary,indent=2));(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
if any(x['status']!='pass'for x in summary):sys.exit(1)
