"""Verify a same-file human edit remains intact and isn't silently ignored by source promotion."""
import json,os,pathlib,subprocess,sys,tempfile
from hashlib import sha256
root=pathlib.Path(__file__).resolve().parents[1];exe=pathlib.Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(prefix="aero external writer ") as f:
 p=pathlib.Path(f);src=p/'lobby.aero';initial=(root/'fixtures/content/src/lobby.aero').read_text();src.write_text(initial);pub=p/'new-artifacts';pub.mkdir();proc=subprocess.Popen([str(exe),'author','cli'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,env={**os.environ,'AERO_CONTENT_SOURCE':str(src),'AERO_PROMOTION_DIR':str(pub)});i=0
 def ask(op):
  global i
  i+=1;proc.stdin.write((json.dumps({'v':1,'id':i,'op':op})+'\n').encode());proc.stdin.flush();return json.loads(proc.stdout.readline())
 def edit(verb,**kwargs):return ask({'verb':'edit','change':{'verb':verb,**kwargs}})
 try:
  base=int(ask({'verb':'bookmark'})['result']['generation']);s=edit('stage',base=base,fog_milli=78);tx=s['result'].get('transaction',s['result'].get('tx'));a=edit('apply',base=base,transaction=tx);assert a['status']=='ok',a
  now=int(ask({'verb':'bookmark'})['result']['generation'])
  human=initial.replace('density=0.04','density=0.042');assert human!=initial;src.write_text(human);new_hash=sha256(src.read_bytes()).hexdigest()
  v=edit('promote',base=now,transaction=tx);same=sha256(src.read_bytes()).hexdigest()==new_hash
  result={'human_source_intact':same,'promotion_result':v,'export_count':len(list(pub.iterdir()))};print(json.dumps(result))
  if not same or v['status']!='error' or result['export_count']:sys.exit(1)
 finally:proc.stdin.close();proc.wait(timeout=5)
