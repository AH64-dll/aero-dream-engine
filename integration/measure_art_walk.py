"""Measure a full software/hardware route with explicit artifact origin. Use only a fresh output dir."""
import argparse,json,os,pathlib,resource,subprocess,time
from hashlib import sha256
p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('pack',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();out=a.out.resolve()
begin=time.perf_counter_ns();x=subprocess.run([str(a.binary.resolve()),'adventure-demo','--render','--out',str(out)],capture_output=True,env={**os.environ,'AERO_ART_PACK':str(a.pack.resolve())},timeout=180);print(x.stderr.decode())
if x.returncode:raise SystemExit(x.returncode)
j=json.loads(x.stdout);rows=json.loads((out/'presentation-phases.json').read_text());assert j['final']['stamps']==1 and len(j['areas'])==6 and rows[0]['source']=='external pinned cooked file' and rows[0]['storage_read_ns']>0 and rows[0]['art_sha256']==sha256(a.pack.read_bytes()).hexdigest() and len(rows)>6 and len(list(out.glob('*.ppm')))==len(rows)-1
r={'binary_sha256':sha256(a.binary.read_bytes()).hexdigest(),'captured_frames':len(rows)-1,'elapsed_ns':time.perf_counter_ns()-begin,'peak_child_rss_kib_linux':resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,'disk_bytes':rows[0]['bytes'],'first_frame_us':rows[1]['offscreen_frame_complete_us'],'gpu_memory_budget_measured':False,'target_victus_measured':False,'frames':'real readbacks, not physical display; cold disk cache state not controlled'}
(out/'timing-summary.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r))
