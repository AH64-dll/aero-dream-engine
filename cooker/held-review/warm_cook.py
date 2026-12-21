"""Record 100 warm K2 CLI cooks with real source and verified artifact reads."""
import argparse, csv, hashlib, json, subprocess, tempfile, time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('cook',type=Path);p.add_argument('out',type=Path)
a=p.parse_args();out=a.out.resolve();exe=a.cook.resolve()
out.mkdir(parents=True,exist_ok=False)
source=ROOT/'fixtures/content/src/lobby.aero'
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def timed(*argv):
    t=time.monotonic_ns()
    x=subprocess.run([str(exe),*map(str,argv)],capture_output=True,timeout=10,check=True,text=True)
    return time.monotonic_ns()-t,x.stdout
def parse(s):return dict(x.split('=') for x in s.splitlines()[0].split())
def percent(a,p):return sorted(a)[int((len(a)-1)*p)]
with tempfile.TemporaryDirectory(prefix='b-k2-warm-') as path:
    d=Path(path)/'cache'
    cold,raw=timed('cook',source,d); base=parse(raw)
    assert base['written']=='31' and base['hits']=='0'
    initial={str(f.relative_to(d)):(f.stat().st_mtime_ns,sha(f)) for f in sorted(d.glob('*/*'))}
    rows=[]
    for i in range(108):
        n,raw=timed('cook',source,d); r=parse(raw)
        assert r['digest']==base['digest'] and r['hits']=='31' and r['written']==r['repaired']==r['payload_write_bytes']=='0'
        assert int(r['existing_checked_bytes'])>0
        if i>=8:rows.append([i-7,n,r['digest'],int(r['hits']),int(r['existing_checked_bytes'])])
    assert len(rows)==100
    assert initial=={str(f.relative_to(d)):(f.stat().st_mtime_ns,sha(f)) for f in sorted(d.glob('*/*'))}
    with (out/'samples.csv').open('w') as f:
        w=csv.writer(f);w.writerow(['sample','elapsed_ns','digest','hits','existing_checked_bytes']);w.writerows(rows)
    val,raw=timed('verify',d,base['digest'])
    measure=[r[1] for r in rows]
    report={'cold_wall_ns':cold,'verified_reload_wall_ns':val,'warm_p50_wall_ns':percent(measure,.5),
        'warm_p95_wall_ns':percent(measure,.95),'warm_max_wall_ns':max(measure),'source_sha256':sha(source),
        'verified':parse(raw),'binary_sha256':sha(exe),'untimed_warmups':8,'measured_warm':100,
        'caveat':'Whole CLI parse/compile-plan/verified-cache stat/hash plus process launch on cloud; no game frame, GPU timing, edit-to-verification, model inference, or cold OS-page-cache claim.'}
    (out/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report,indent=2))
