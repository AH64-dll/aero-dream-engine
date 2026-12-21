"""Closed, first-party Linux native rule benchmark. See README before running."""
from pathlib import Path
import argparse,csv,hashlib,json,os,platform,resource,select,signal,statistics,struct,subprocess,sys,tempfile,time
from contextlib import closing
D=Path(__file__).resolve().parent;ROOT=D.parent.parent;OUT=ROOT/'target'/'e-worker';ART=ROOT/'reports'/'G2'/'E'/'worker';N=100
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def dumps(x):return json.dumps(x,sort_keys=True,separators=(',',':'))
def build():
    OUT.mkdir(parents=True,exist_ok=True);ART.mkdir(parents=True,exist_ok=True)
    subprocess.run(['cargo','build','--offline','--locked','--release','-p','aero-simulation'],cwd=ROOT,check=True)
    base=Path(os.environ.get('CARGO_TARGET_DIR',ROOT/'target'))/'release'
    if not base.is_absolute():base=ROOT/base
    extern=['--extern','aero_simulation='+str(base/'libaero_simulation.rlib'),'-L','dependency='+str(base/'deps')]
    times={};manifest={}
    for k,args,src in [('static',extern,'main.rs'),('worker',extern,'main.rs'),('libaero_rules.so',['--crate-type=cdylib',*extern],'abi.rs'),('abi',['--cfg','abi'],'main.rs')]:
        t=time.perf_counter_ns();subprocess.run(['rustc','--edition=2021','-C','opt-level=2','-C','panic=abort',*args,str(D/src),'-o',str(OUT/k)],check=True);times[k]=(time.perf_counter_ns()-t)/1e6;manifest[k]=digest(OUT/k)
    for cfg in ('wrong_version','wrong_schema','wrong_layout','wrong_features','missing_symbol'):
        subprocess.run(['rustc','--edition=2021','-C','opt-level=2','-C','panic=abort','--crate-type=cdylib','--cfg',cfg,*extern,str(D/'abi.rs'),'-o',str(OUT/(cfg+'.so'))],check=True)
    return times,manifest
class Refusal(Exception):pass
def guard(ok,why):
    if not ok:raise Refusal(why)
def read(fd,n,deadline):
    data=bytearray()
    while len(data)<n:
        ready=select.select([fd],[],[],max(0,deadline-time.monotonic()))[0]
        if not ready:raise Refusal('timeout')
        try:got=os.read(fd,n-len(data))
        except BlockingIOError:continue
        if not got:raise Refusal('worker-eof')
        data.extend(got)
    return bytes(data)
def rss(pid):
    try:
        s=Path(f'/proc/{pid}/status').read_text()
        return int(next(x.split()[1] for x in s.splitlines() if x.startswith('VmRSS:')))
    except (OSError,StopIteration):return 0
def limits():
    # Failure-containment only, not a security sandbox for third-party libraries.
    resource.setrlimit(resource.RLIMIT_CORE,(0,0));resource.setrlimit(resource.RLIMIT_NOFILE,(24,24))
    resource.setrlimit(resource.RLIMIT_AS,(192*1024**2,192*1024**2))
class W:
    def __init__(self,k,gen,rev,pins):
        guard(k in ('static','worker','abi') and gen>0 and rev in (1,2),'wrong-manifest')
        for f in [k]+(['libaero_rules.so'] if k=='abi' else []):
            guard(pins.get(f)==digest(OUT/f),'artifact-mismatch')
        arch=platform.machine();guard(arch in ('x86_64','aarch64'),'unsupported-target')
        target=62 if arch=='x86_64' else 183
        for f in [k]+(['libaero_rules.so'] if k=='abi' else []):
            with (OUT/f).open('rb') as r:head=r.read(20)
            check_target(head,target)
        self.k,self.gen,self.rev,self.q=k,gen,rev,0
        self.p=subprocess.Popen([str(OUT/k)],cwd=OUT,env={'LC_ALL':'C'},stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,close_fds=True,preexec_fn=limits)
        os.set_blocking(self.p.stdin.fileno(),False)
        try:guard(read(self.p.stdout.fileno(),8,time.monotonic()+3)==b'AEROK3\x01\x14','bad-handshake')
        except BaseException:self.close();raise
    def close(self):
        if self.p.poll() is None:self.p.kill()
        self.p.wait(timeout=2)
        try:self.p.stdin.close()
        except BrokenPipeError:pass
        self.p.stdout.close()
    def query(self,rows,seq=None,timeout=0.5):
        self.q+=1;q=self.q;h=struct.pack('<5I',1,self.gen,self.rev,q,len(rows));fd=self.p.stdout.fileno()
        guard(1<=len(rows)<=512,'batch-limit')
        due=time.monotonic()+timeout;payload=memoryview(h+b''.join(struct.pack('<5I',*r)for r in rows));wf=self.p.stdin.fileno()
        while payload:
            if not select.select([],[wf],[],max(0,due-time.monotonic()))[1]:raise Refusal('timeout')
            try:sent=os.write(wf,payload)
            except BlockingIOError:continue
            except (BrokenPipeError,OSError):raise Refusal('worker-eof')
            if not sent:raise Refusal('worker-eof')
            payload=payload[sent:]
        r=read(fd,20,due)
        validate_reply(r,self.gen,self.rev,q if seq is None else seq,len(rows))
        return list(struct.unpack('<'+'I'*len(rows),read(fd,4*len(rows),due)))
def check_target(h,target):
    guard(len(h)==20 and h[:6]==bytes.fromhex('7f454c460201') and int.from_bytes(h[18:20],'little')==target,'wrong-target')
def validate_reply(h,g,v,q,n):
    guard(len(h)==20,'wrong-length');version,gen,revision,seq,count=struct.unpack('<5I',h)
    guard(version==1,'wrong-schema');guard(gen==g,'stale-generation');guard(revision==v,'wrong-revision');guard(seq==q,'stale-sequence');guard(count==n,'wrong-length')
def cases():
    corp=list(csv.DictReader((ROOT/'fixtures/gameplay/mask-timing.csv').open()))
    rows={v:[]for v in(1,2)}
    for c in corp:rows[int(c['revision'])].append(tuple(int(c[k]) for k in ('mask','tick','closing','hp','damage')))
    return rows
def expected(r,v):mask,t,c,h,d=r;return max(0,h-d-int(v==2 and d==2)) if mask==31 and t<c else h
def must_fail(out,label,f,reason):
    try:f()
    except Refusal as e:
        guard(str(e)==reason,'wrong-negative:'+label+':'+str(e));out[label]=reason;return
    raise Refusal('unexpected-accept:'+label)
def main():
    build_ms,pins=build();caps=cases();results=[];negative={};peaks={};worker=None
    seq=['static','worker','abi']
    try:
        # For each sample, static includes fresh process. Resident arms measure
        # request-to-readback, and separate candidate install cost.
        for k in seq:
            high=0;workers={}
            try:
                for i in range(N):
                    rev=(i%2)+1;t=time.perf_counter_ns();born=0.
                    if k=='static' or rev not in workers:
                        w=W(k,rev,rev,pins);born=(time.perf_counter_ns()-t)/1e6;workers[rev]=w
                    w=workers[rev]
                    got=w.query(caps[rev]);guard(got==[expected(r,rev)for r in caps[rev]],'output-mismatch')
                    total=(time.perf_counter_ns()-t)/1e6;resident=rss(w.p.pid);high=max(high,sum(rss(x.p.pid) for x in workers.values()))
                    results.append((k,i,rev,len(got),round(born,5),round(total,5),resident))
                    if k=='static':w.close();del workers[rev]
            finally:
                for w in workers.values():w.close()
            peaks[k]=high
        # Failure injection on owned child processes only; no third-party inputs.
        for k in ['worker','abi']:
            active=W(k,1,1,pins)
            try:
                guard(active.query(caps[1])==[expected(r,1)for r in caps[1]],'old-invalid')
                for fault in ['exit','timeout']:
                    trial=W(k,2,2,pins)
                    try:
                        if fault=='exit':trial.p.kill();trial.p.wait(2)
                        else:os.kill(trial.p.pid,signal.SIGSTOP)
                        must_fail(negative,k+'-before-'+fault,lambda:trial.query((caps[2]*3)[:512] if fault=='timeout' else caps[2],timeout=.04),'worker-eof' if fault=='exit' else 'timeout')
                    finally:trial.close()
                    guard(active.query(caps[1])==[expected(r,1)for r in caps[1]],'old-not-retained')
                promoted=W(k,2,2,pins)
                try:
                    guard(promoted.query(caps[2])==[expected(r,2)for r in caps[2]],'candidate-invalid')
                    peaks[k+'-transition']=rss(active.p.pid)+rss(promoted.p.pid)
                    os.kill(promoted.p.pid,signal.SIGSTOP)
                    must_fail(negative,k+'-after-promote-timeout',lambda:promoted.query(caps[2],timeout=.04),'timeout')
                    os.kill(promoted.p.pid,signal.SIGCONT)
                    late=read(promoted.p.stdout.fileno(),20,time.monotonic()+1)
                    must_fail(negative,k+'-actual-late-after-rollback',lambda:validate_reply(late,active.gen,active.rev,active.q,len(caps[1])),'stale-generation')
                    promoted.p.kill();promoted.p.wait(2)
                    must_fail(negative,k+'-after-promote',lambda:promoted.query(caps[2]),'worker-eof')
                    guard(active.query(caps[1])==[expected(r,1)for r in caps[1]],'stable-fallback-lost')
                finally:promoted.close()
            finally:active.close()
        # Trust anchors held in supervisor; envelope can't select binaries/paths.
        canonical_lib=(OUT/'libaero_rules.so').read_bytes()
        try:
            for cfg in ('wrong_version','wrong_schema','wrong_layout','wrong_features','missing_symbol'):
                (OUT/'libaero_rules.so').write_bytes((OUT/(cfg+'.so')).read_bytes())
                manifest={**pins,'libaero_rules.so':digest(OUT/'libaero_rules.so')}
                bad=W('abi',3,1,manifest)
                try:must_fail(negative,'abi-'+cfg,lambda:bad.query(caps[1]),'worker-eof')
                finally:bad.close()
        finally:(OUT/'libaero_rules.so').write_bytes(canonical_lib)
        header=(OUT/'worker').read_bytes()[:20];must_fail(negative,'wrong-target',lambda:check_target(header,0),'wrong-target')
        must_fail(negative,'changed-artifact',lambda:W('worker',1,1,dict(pins,worker='0'*64)),'artifact-mismatch')
        for label,fields,e in [('old-epoch',(1,2,1,4,1),'stale-generation'),('delayed-sequence',(1,1,1,3,1),'stale-sequence'),('wrong-schema',(2,1,1,4,1),'wrong-schema'),('wrong-revision',(1,1,2,4,1),'wrong-revision'),('bounds',(1,1,1,4,2),'wrong-length')]:
            must_fail(negative,label,lambda:validate_reply(struct.pack('<5I',*fields),1,1,4,1),e)
        with (ART/'samples.csv').open('w')as f:
            wr=csv.writer(f);wr.writerow(['path','trial','revision','rows_verified','install_ms','end_to_end_ms','rss_kib']);wr.writerows(results)
        med={k:statistics.median(x[5] for x in results if x[0]==k)for k in seq}
        report={'status':'pass','scope':'K3 192 rows/revision, 384 distinct; 300 IPC CPU trials; no GPU or full-game timing','cpu':platform.machine(),'toolchain':subprocess.check_output(['rustc','-V'],text=True).strip(),'new_binary_compile_ms_one_run':build_ms,'pins':pins,'median_ms':med,'sampled_child_rss_sum_peak_kib':peaks,'faults':negative,'source_inputs_sha256':digest(ROOT/'fixtures/gameplay/mask-timing.csv'),'limitations':['static and resident samples have intentionally different process-lifetime costs','both revisions are prebuilt; not source change to verified game','cold build timings not 100 paired native recompiles','RSS sums may double count shared pages and miss shorter peaks','failure resume is verified for scalar K3 rule only, not full game rollback','trusted local development artifacts only; not a hostile plugin sandbox']}
        (ART/'summary.json').write_text(json.dumps(report,indent=2)+'\n');print(dumps(report))
    finally:
        if worker:worker.close()
if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,default=ART,help='dedicated receipt directory');a=ap.parse_args();ART=a.out.resolve()
    with tempfile.TemporaryDirectory(prefix='aero-first-party-worker-')as folder:
        OUT=Path(folder);main()
