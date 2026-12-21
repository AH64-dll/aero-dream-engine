"""Scoped instrumented warm R editor tests. Not model latency / 1080p target / end-user latency.
Per sample create a clean editor process, warm up two completed player images, time real file-independent
validated stage/apply + resulting decoded image or normal-input hit proven at exact expected tick.
Startup, restore and the first two warmup frames are EXCLUDED from those figures. No agents simulated here."""
import csv,base64,hashlib,io,json,math,os,pathlib,subprocess,time,statistics,argparse
from PIL import Image
P=argparse.ArgumentParser(description=__doc__);P.add_argument('exe',type=pathlib.Path);P.add_argument('out',type=pathlib.Path);P.add_argument('--rounds',type=int,default=100);a=P.parse_args();exe=a.exe.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
clock=time.perf_counter_ns
def dt(t):return (clock()-t)/1e6
def run(i,kind):
 with subprocess.Popen([str(exe),'author','cli'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL) as p:
  msgid=0
  def ask(v,**kw):
   nonlocal msgid
   msgid+=1;q=dict(v=1,id=msgid,op=dict(verb=v,**kw));p.stdin.write((json.dumps(q)+'\n').encode());p.stdin.flush()
   line=p.stdout.readline(600000)
   if not line:raise RuntimeError('host returned no data')
   r=json.loads(line)
   if r.get('id')!=msgid or r.get('status')!='ok':raise ValueError(r.get('code','bad reply'))
   return r['result']
  def edit(v,**kw):return ask('edit',change=dict(verb=v,**kw))
  def obs():
   r=ask('observe');buf=base64.b64decode(r['data'],validate=True);im=Image.open(io.BytesIO(buf))
   assert r['mime']=='image/png' and r['proof']=='completed-frame' and im.format=='PNG' and r['camera']=='player' and r['truncated'] is False
   im.load();return r,hashlib.sha256(im.tobytes()).hexdigest()
  try:
   # Both arms begin at same actual place facing the target; no teleport or HP writes.
   for key,n in [('right',20),('forward',30)]:
    ask('hold',key=key,down=True);ask('step',ticks=n,pulse=None);ask('release')
   old,oh=obs();_,oh2=obs();assert oh==oh2
   now=clock()
   field={'fog_milli':70+int(i%2)*20} if kind=='fog_pixel' else {'sword_start':6 if i%2==0 else 4}
   target=list(field.values())[0];t=edit('stage',base=1,**field)['transaction'];ap=edit('apply',base=1,transaction=t);ta=dt(now)
   if kind=='fog_pixel':
    new,nh=obs();ok=(new['context']['session']==old['context']['session'] and new['camera']==old['camera'] and new['tick']==old['tick'] and int(new['generation'])==2 and new['context']['content']!=old['context']['content'] and nh!=oh)
   else:
    assert not ap['new_hit'];ask('step',ticks=1,pulse='attack');ask('step',ticks=target-1,pulse=None);assert not edit('compare',transaction=t)['new_hit']
    ask('step',ticks=1,pulse=None);ok=bool(edit('compare',transaction=t)['new_hit'])
   if not ok:raise ValueError('did not observe changed outcome')
   total=dt(now);return [kind,i+1,target,ta,total,'verified']
  finally:p.stdin.close();p.wait(timeout=8)
def q(v,num):
 s=sorted(v);t=(len(s)-1)*num;j=int(t);return s[j]+(s[min(j+1,len(s)-1)]-s[j])*(t-j)
rows=[]
with (out/'raw.csv').open('w',buffering=1)as f:
 w=csv.writer(f);w.writerow(['case','round','edited_value','stage_apply_ms','stage_verified_ms','result'])
 for i in range(a.rounds):
  for kind in (['fog_pixel','rule_hit'] if i%2==0 else ['rule_hit','fog_pixel']):
   try:r=run(i,kind)
   except Exception as e:r=[kind,i+1,None,None,None,'failed:'+str(e)]
   w.writerow(r);rows.append(r)
report={'binary':hashlib.sha256(exe.read_bytes()).hexdigest(),'scope':'real warm-initialized R dev host 240x136 offscreen, two alternating values per class, local software GL; no G/G+, user/model or target GPU timings; excludes process creation and initial warmup, includes normal button simulation for rule.','summary':{}}
for name in ('fog_pixel','rule_hit'):
 r=[row for row in rows if row[0]==name];v=[row[4]for row in r if row[-1]=='verified']
 report['summary'][name]={'attempts':len(r),'completed':len(v),'failures':len(r)-len(v),'verified_ms':{k:q(v,f)for k,f in [('p50',.5),('p95',.95),('p99',.99)]} if v else None}
(out/'summary.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
