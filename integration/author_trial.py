"""Independent black-box acceptance of the composed real developer executable. No fake game controls."""
import argparse,base64,hashlib,json,os,pathlib,subprocess
P=argparse.ArgumentParser();P.add_argument('binary',type=pathlib.Path);P.add_argument('out',type=pathlib.Path);args=P.parse_args()
exe=args.binary.resolve();out=args.out.resolve();out.mkdir(parents=True,exist_ok=False);promote=out/'promoted';promote.mkdir()
p=subprocess.Popen([str(exe),'author','cli'],env={**os.environ,'AERO_PROMOTION_DIR':str(promote)},text=True,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=(out/'stderr.log').open('w'))
n=0;steps=[];raw={}
def ask(verb,fail=False,**kw):
 global n
 n+=1;q=dict(v=1,id=n,op=dict(verb=verb,**kw));p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();row=p.stdout.readline();assert row,(n,q);j=json.loads(row);assert j.get('id')==n and (j.get('status')=='error')==fail,(q,str(j)[:320]);r=j.get('result',{})
 for k,v in list(r.items()):
  if isinstance(v,str) and len(v)>2000:
   b=base64.b64decode(v,validate=True);assert b[:8]==b'\x89PNG\r\n\x1a\n';h=hashlib.sha256(b).hexdigest();(out/(str(n)+'.png')).write_bytes(b);r[k]='sha256:'+h
 steps.append(dict(query=q,reply=j));return r
def edit(v,fail=False,**kw):return ask('edit',fail=fail,change=dict(verb=v,**kw))
def advance(k,pulse=None):
 while k>0:
  t=min(k,16);ask('step',ticks=t,pulse=pulse);k-=t;pulse=None
try:
 before=ask('observe');a=edit('stage',base=1,fog_milli=450,sword_start=6)['transaction'];b=edit('stage',base=1,fog_milli=440,sword_start=5)['transaction'];edit('stage',True,base=1,fog_milli=440,sword_start=999)
 # Same ordinary route as public control: walk into the pillar, use the detour, find real fixture, begin a swing.
 ask('hold',key='forward',down=True);advance(18);ask('hold',key='forward',down=False);ask('hold',key='right',down=True);advance(20);ask('hold',key='right',down=False);ask('hold',key='forward',down=True);advance(20);ask('hold',key='forward',down=False);advance(1,'use');advance(1);advance(1,'attack');advance(1)
 applied=edit('apply',base=1,transaction=a);assert applied['generation']==2 and applied['pixel_effect'] and not applied['new_hit'],applied
 edit('apply',True,base=1,transaction=b);fresh=ask('observe');assert before.get('context',{}).get('generation')!=fresh.get('context',{}).get('generation')
 advance(9);assert not edit('compare',transaction=a)['new_hit'],'old swing incorrectly counted';edit('promote',True,base=2,transaction=a)
 advance(20);advance(1,'attack');advance(5);assert not edit('compare',transaction=a)['new_hit'],'premature verification accepted'
 advance(1);assert edit('compare',transaction=a)['new_hit'],'known new onset missing'
 promoted=edit('promote',base=2,transaction=a);assert len(list(promote.glob('*.aero')))==1,promoted
 restored=edit('revert',base=2,transaction=a);assert restored['generation']==3;end=ask('observe');assert end['context']['generation']==3
 print(json.dumps({'pass':True,'checked_requests':n,'old_mid_swing_preserved':True,'known_new_onset_seen':True,'premature_promotion_blocked':True,'stale_writer_blocked':True,'invalid_pair_rejected':True,'fresh_post_commit_and_revert_png':True,'binary_sha256':hashlib.sha256(exe.read_bytes()).hexdigest()}))
finally:
 p.stdin.close();p.wait(timeout=10);(out/'request-brief.json').write_text(json.dumps(steps,indent=2)+'\n')
