from pathlib import Path
import os,subprocess as sp,time,json,hashlib,sys
exe=Path(sys.argv[1]).resolve();work=Path(sys.argv[2]).resolve();work.mkdir(parents=True,exist_ok=False)
source=Path(sys.argv[3]).resolve();env={**os.environ,'SDL_VIDEODRIVER':'dummy','SDL_AUDIODRIVER':'dummy','LIBGL_ALWAYS_SOFTWARE':'1','EGL_PLATFORM':'surfaceless'}
def run(args,ok=True):
 a=sp.run([exe,*args],env=env,cwd=source,capture_output=True,timeout=45)
 if (a.returncode==0)!=ok:raise RuntimeError((list(map(str,args)),a.returncode,a.stderr))
 return a.stdout.decode()+a.stderr.decode()
bad=work/'valid-edits.json';bad.write_text(json.dumps([{'before_tick':1,'expected_revision':1,'rules':json.loads((source/'rules/adventure.v1.json').read_text())}]))
run(['adventure-demo','--edits',bad],False);snap=work/'session.sav';record=work/'session.csv';proc=sp.Popen([exe,'adventure','--replay',source/'fixtures/gameplay/adventure/scripted-normal.csv','--stop','185','--record',record,'--save',snap,'--reduced-motion'],env=env,cwd=source,stdout=sp.PIPE,stderr=sp.PIPE);samples=0;maxlisten=0
while proc.poll() is None:
 try:
  p=Path('/proc')/str(proc.pid);inodes=set()
  for fd in (p/'fd').iterdir():
   try:
    dst=os.readlink(fd)
    if dst.startswith('socket:['):inodes.add(dst[8:-1])
   except FileNotFoundError:pass
  n=0
  for f in ['tcp','tcp6']:
   for l in (p/'net'/f).read_text().splitlines()[1:]:
    w=l.split()
    if w[3]=='0A' and w[9] in inodes:n+=1
  samples+=1;maxlisten=max(maxlisten,n)
 except (FileNotFoundError,ProcessLookupError):pass
 time.sleep(.025)
stdout,stderr=proc.communicate(timeout=5);assert proc.returncode==0 and samples>8 and maxlisten==0,(stdout,stderr,samples,maxlisten)
expected=work/'replayed.sav';run(['adventure-demo','--input',record,'--save',expected]);assert snap.read_bytes()==expected.read_bytes();end=json.loads(run(['adventure-demo','--load',snap]));assert end['final']['stamps']==1
raw=json.loads(snap.read_text());raw['world'][0]^=1;bad=work/'corrupt.sav';bad.write_text(json.dumps(raw));assert 'corrupt' in run(['adventure-demo','--load',bad],False)
legacy=source/'fixtures/gameplay/migration-v2';legacyout=work/'restored-old.sav';run(['import-standalone-v2',legacy/'660.json',legacyout]);r=json.loads(run(['adventure-demo','--load',legacyout]));assert r['final']['stamps']==1
run(['import-standalone-v2',legacy/'170.json',work/'rejected.sav'],False);assert not (work/'rejected.sav').exists()
report={'sha256':hashlib.sha256(exe.read_bytes()).hexdigest(),'observations':samples,'max_tcp_listeners_during_sampled_process':maxlisten,'controls':'185 real SDL dummy ticks; exact saved and replayed bytes; one stamp on continuation','old_standalone_schema2':'t660 import + recovery to one stamp; active old scatter t170 explicitly refused','ship_ignores_user_edits':True,'corrupt_save_refused':True,'scope':'sampled process TCP LISTEN, not network sandbox/guarantee against all possible code or future builds; no human screen or sound'}
(work/'summary.json').write_text(json.dumps(report,indent=2)+'\n');print(report)
