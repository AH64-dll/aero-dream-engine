"""Paired native behavior-selector rebuild + genuine game checkpoint restore + 192-case verification.
Unlike check.py's prebuilt IPC microbench, statically linking a new artifact is timed each trial.
Requires pinned Cargo dependencies, rustc, and an explicit standalone app executable.
"""
import argparse,csv,hashlib,importlib.util,json,os,pathlib,platform,shutil,statistics,subprocess,tempfile,time
D=pathlib.Path(__file__).resolve().parent;ROOT=D.parents[1];spec=importlib.util.spec_from_file_location("ctl",D/'check.py');ctl=importlib.util.module_from_spec(spec);spec.loader.exec_module(ctl)
def run():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('game',type=pathlib.Path);ap.add_argument('--out',type=pathlib.Path,required=True);ap.add_argument('--n',type=int,default=100);v=ap.parse_args();assert 1<=v.n<=100;v.out.mkdir(parents=True,exist_ok=True)
 subprocess.run(['cargo','build','--offline','--locked','--release','-p','aero-simulation'],cwd=ROOT,check=True)
 base=pathlib.Path(os.environ.get('CARGO_TARGET_DIR',ROOT/'target'))/'release';base=base.resolve();extern=['--extern','aero_simulation='+str(base/'libaero_simulation.rlib'),'-L','dependency='+str(base/'deps')]
 targets=('static','worker','abi');seq=[];old={};rows=ctl.cases();ms=lambda x:(time.perf_counter_ns()-x)/1e6
 def build(source,target,args):
  subprocess.run(['rustc','--edition=2021','-C','opt-level=2','-C','panic=abort',*args,str(source),'-o',str(target)],check=True,stdout=subprocess.DEVNULL)
 (v.out/'rebuild-partial.ndjson').write_text('')
 with tempfile.TemporaryDirectory(prefix="aero-warm-linked-") as directory:
  top=pathlib.Path(directory);pinned=top/'game';pinned.write_bytes(v.game.read_bytes());pinned.chmod(0o700)
  checkpoints=[]
  for tick in (1,61,66):
   checkpoint=top/f'{tick}.json';subprocess.run([str(pinned),'demo','--ticks',str(tick),'--save',str(checkpoint)],check=True,stdout=subprocess.DEVNULL);checkpoints.append((tick,bytes(json.loads(checkpoint.read_text())['payload']['world'])))
  loader=top/'abi_loader';build(D/'main.rs',loader,['--cfg','abi','--cfg','restore_trial',*extern])
  try:
   for trial in range(-1,v.n): # unreported primer per arm, then balanced arm order
    rev=1+((trial+1)%2);flag='behavior_one'if rev==1 else'behavior_two';subset=targets[trial%3:]+targets[:trial%3];tick,ck=checkpoints[trial%3]
    for arm in subset:
     i=targets.index(arm);work=top/f'{arm}-{trial}';work.mkdir();ctl.OUT=work
     start=time.perf_counter_ns();(work/'world.checkpoint').write_bytes(ck)
     if arm=='abi':
      shutil.copyfile(loader,work/'abi');(work/'abi').chmod(0o700);build(D/'abi.rs',work/'libaero_rules.so',['--crate-type=cdylib','--cfg',flag,*extern]);files=('abi','libaero_rules.so')
     else:
      build(D/'main.rs',work/arm,['--cfg','restore_trial','--cfg',flag,*extern]);files=(arm,)
     compile_ms=ms(start);pins={f:ctl.digest(work/f)for f in files};new=ctl.W(arm,trial+3,rev,pins)
     try:
      actual=new.query(rows[rev]);assert actual==[ctl.expected(r,rev)for r in rows[rev]]
      elapsed=ms(start);resident=ctl.rss(new.p.pid)+ (ctl.rss(old[arm][0].p.pid)if arm in old and arm!='static'else 0)
      if trial>=0:seq.append({'trial':trial,'arm':arm,'revision':rev,'order':subset.index(arm)+1,'checkpoint_tick':tick,'checkpoint_bytes':len(ck),'checkpoint_sha256':hashlib.sha256(ck).hexdigest(),'candidate_sha256':pins[files[-1]],'rows':len(actual),'compile_stage_ms':round(compile_ms,5),'verified_ms':round(elapsed,5),'sampled_children_kib':resident})
      if trial>=0:
       with (v.out/'rebuild-partial.ndjson').open('a')as stream:stream.write(json.dumps(seq[-1])+'\n')
     except BaseException:new.close();raise
     if arm in old:
      prev,p=old.pop(arm);prev.close();shutil.rmtree(p)
     if arm=='static':new.close();shutil.rmtree(work)
     else:old[arm]=(new,work)
  finally:
   for w,_ in old.values():w.close()
 with (v.out/'rebuild.csv').open('w')as f:
  wr=csv.DictWriter(f,seq[0].keys());wr.writeheader();wr.writerows(seq)
 by={}
 for arm in targets:
  t=sorted(r['verified_ms']for r in seq if r['arm']==arm);by[arm]={'p50_ms':statistics.median(t),'p95_ms':t[min(len(t)-1,int(.95*len(t)))],'n':len(t)}
 report={'scope':'native revision-selector change, rustc relink, process readiness, real game checkpoint reconstruct, 192 independent K3 cases per edit. Not a full rendering/game rebuild or model-task score. Runtime controls only; not loader for third-party code.','counts':len(seq),'results':by,'host_arch':platform.machine(),'human_or_victus':False,'compiler_flags':'--edition=2021 -C opt-level=2 -C panic=abort; same prebuilt D release library; 1 unreported primer/arm; balanced arm order alternating revision; background build load unisolated','checkpoint_source_binary_sha256':hashlib.sha256(v.game.read_bytes()).hexdigest(),'source_comparison':'static and process use the exact same recompiled fixed client; dynamic regenerates only first-party cdylib plus fixed disposable loader. Each new candidate must restore the same actual world checkpoint and pass on independent corpus. IPC not full end-to-end native editing.'}
 (v.out/'rebuild-summary.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':run()
