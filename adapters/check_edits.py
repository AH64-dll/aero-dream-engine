"""Local known-path candidate/rollback test. No authority to promote this project."""
from pathlib import Path
from tempfile import TemporaryDirectory
import base64,contextlib,hashlib,json,os,subprocess,sys
def main():
 exe=Path(sys.argv[1]).resolve();target=Path(sys.argv[2]);rows=[];seq=0
 with TemporaryDirectory(prefix="Aero nonpublished test ")as td:
  proc=subprocess.Popen([str(exe),"author","cli"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env={**os.environ,'AERO_PROMOTION_DIR':td})
  def ask(op,id=None):
   nonlocal seq
   if id is None:seq+=1;id=seq
   msg={'v':1,'id':id,'op':op};proc.stdin.write((json.dumps(msg)+'\n').encode());proc.stdin.flush();line=proc.stdout.readline()
   if not line:raise RuntimeError('host exited unexpectedly')
   r=json.loads(line)
   if 'data' in r.get('result',{}):
    b=base64.b64decode(r['result'].pop('data'),validate=True);r['result']['png_sha256']=hashlib.sha256(b).hexdigest()
   rows.append({'request':msg,'receipt':r});return r
  def edit(verb,id=None,**kw):return ask({'verb':'edit','change':{'verb':verb,**kw}},id)
  try:
   initial=ask({'verb':'observe'})['result'];gen=int(initial['generation']);take=lambda:ask({'verb':'observe'})['result']
   bad=edit('stage',base=gen,fog_milli=97,sword_start=245)
   assert bad['status']=='error' and bad['code']=='edit-range';assert take()['png_sha256']==initial['png_sha256']
   invalid=edit('stage',base=gen,fog_milli=97,sword_start=90);assert invalid['status']=='error';assert take()['png_sha256']==initial['png_sha256']
   st=edit('stage',base=gen,fog_milli=95,sword_start=6);assert st['status']=='ok',st
   tx=st['result'].get('transaction',st['result'].get('tx'));assert isinstance(tx,int),st
   assert edit('compare',transaction=tx)['status']=='ok'
   app=edit('apply',base=gen,transaction=tx);assert app['status']=='ok',app
   assert edit('apply',id=seq,base=gen,transaction=tx)==app
   assert edit('apply',id=seq,base=gen+1,transaction=tx)['code']=='idempotency-conflict'
   after=take();assert after['camera']=='player' and after['tick']==initial['tick'] and int(after['generation'])>gen and after['png_sha256']!=initial['png_sha256']
   promoted=edit('promote',base=int(after['generation']),transaction=tx);assert promoted['status']=='error',promoted
   assert not list(Path(td).iterdir()),'unverified edit persisted'
   assert edit('revert',base=gen,transaction=tx)['status']=='error'
   assert edit('revert',base=int(after['generation']),transaction=tx)['status']=='ok'
   restored=take();assert restored['tick']==initial['tick'] and int(restored['generation'])>int(after['generation'])
   fog=ask({'verb':'inspect','key':'lobby.fog/density'})['result'];assert float(fog['value'])==.04,fog
   assert restored['context']['content']==initial['context']['content'],'restored data differs'
  finally:
   proc.stdin.close()
   try:proc.wait(timeout=5)
   except subprocess.TimeoutExpired:proc.kill();proc.wait(timeout=2)
   target.parent.mkdir(parents=True,exist_ok=True);target.write_text(json.dumps(rows,indent=2)+'\n')
  print('PASS: valid and invalid staged groups, exact retry, ID conflict, stale rollback, changed affected pixels, no unsupported promotion, preserved source and tick.')
if __name__=='__main__':main()
