"""Check an actual geometry-only build change cannot silently reuse an exact-replay campaign save.
Supply an already-clean *disposable* copy (the script makes its own second copy). No original directory mutated."""
import argparse,pathlib,tempfile,subprocess,os,hashlib,json,shutil
P=argparse.ArgumentParser(description=__doc__);P.add_argument('clean',type=pathlib.Path);P.add_argument('out',type=pathlib.Path);a=P.parse_args()
out=a.out.resolve();out.mkdir(parents=True,exist_ok=False);src=a.clean.resolve()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def invoke(cmd,env,path,ok=True):
 q=subprocess.run(list(map(str,cmd)),env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=path,timeout=240)
 if (q.returncode==0)!=ok:raise ValueError(f'{cmd[0]} unexpected status {q.returncode}: {q.stdout[-600:]}')
 return q.stdout
with tempfile.TemporaryDirectory(prefix='aero-f-geom-source-') as home:
 b=pathlib.Path(home);d=b/'src'
 shutil.copytree(src,d,ignore=shutil.ignore_patterns('.git','target','t','reports','__pycache__','.godot'))
 tgt=b/'build';env={**os.environ,'CARGO_TARGET_DIR':str(tgt),'CARGO_INCREMENTAL':'0','CARGO_PROFILE_DEV_DEBUG':'0'}
 scene=d/'fixtures/gameplay/adventure/rooms.csv';binary=tgt/'debug/aero-app';result={}
 for mode in ['original','geometry-only']:
  if mode!='original':
   txt=scene.read_text();old='deep-end,blue-column,scenery,-3200';new='deep-end,blue-column,scenery,-2900'
   if txt.count(old)!=1:raise ValueError('fixture contract changed; no substitution')
   scene.write_text(txt.replace(old,new))
  invoke(['cargo','build','--offline','--locked','-p','aero-app','--bin','aero-app'],env,d)
  save=out/(mode+'.json');invoke([binary,'adventure-demo','--until',43,'--save',save],env,d)
  # A same-revision save must restore. Both seeds go through the same player-control path.
  invoke([binary,'adventure-demo','--until',45,'--load',save],env,d)
  result[mode]={'geometry':sha(scene),'binary':sha(binary),'authority':json.loads(save.read_text())['authority'],'own_save_restored':True}
  if mode!='original':
   msg=invoke([binary,'adventure-demo','--until',45,'--load',out/'original.json'],env,d,False)
   if 'incompatible' not in msg.lower():raise ValueError('wrong cross-geometry refusal: '+msg)
   result['old_save_rejection']=msg.strip()
 if result['original']['authority']==result['geometry-only']['authority']:raise ValueError('same compatibility identity for different geometry')
 (out/'summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
