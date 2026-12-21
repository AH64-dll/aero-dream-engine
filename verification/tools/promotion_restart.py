"""Independently replay the unchanged ordinary route on a freshly booted shipping/headless game.
Use only an authorized new promoted file and a fresh output dir; do not write production assets."""
import argparse,subprocess,os,pathlib,json,hashlib,difflib
root=pathlib.Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser(description=__doc__);p.add_argument('app',type=pathlib.Path);p.add_argument('promoted',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
app=a.app.resolve();base=(root/'fixtures/content/src/lobby.aero').resolve();cand=a.promoted.resolve()
def sha(b):return hashlib.sha256(b).hexdigest()
def start(source,params,ok=True):
 v=subprocess.run([str(app),'demo',*map(str,params)],cwd=root,env={**os.environ,'AERO_CONTENT_SOURCE':str(source)},capture_output=True,text=True,timeout=15)
 if (v.returncode==0)!=ok:raise ValueError((v.returncode,v.stderr,v.stdout[-300:]))
 return v.stderr.strip()
route=root/'scenarios/lobby-normal.tsv'; result={}
for ver,source,expected in [('original',base,66),('promoted',cand,67)]:
 path=out/(ver+'.ndjson');save=out/(ver+'.save');start(source,['--input',route,'--ticks',80,'--trace',path]);rows=[json.loads(t) for t in path.read_text().splitlines()]
 hit=[v['tick'] for v in rows if any(e['kind'].startswith('Hit') for e in v['events'])]
 assert hit==[expected] and rows[-1]['hp']==29 and rows[-1]['valve']
 start(source,['--input',route,'--ticks',63,'--save',save]);r=out/(ver+'-resume.ndjson');start(source,['--load',save,'--ticks',17,'--trace',r]);tail=[json.loads(l)for l in r.read_text().splitlines()]
 assert tail==rows[63:] and tail[0]['tick']==64
 result[ver]={'hash':sha(source.read_bytes()),'full_trace':sha(path.read_bytes()),'hit':hit[0],'resume_ticks':len(tail),'restore_identical':True}
result['old_check_with_changed_data']=start(cand,['--load',out/'original.save','--ticks',1],False)
assert 'mismatch' in result['old_check_with_changed_data'].lower() or 'incompatible' in result['old_check_with_changed_data'].lower()
(out/'source.diff').write_text(''.join(difflib.unified_diff(base.read_text().splitlines(True),cand.read_text().splitlines(True),fromfile='original',tofile='promoted')))
result['binary']=sha(app.read_bytes());(out/'summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
