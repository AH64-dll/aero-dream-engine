"""Offline proof that an ordinary shipping game contains no development schema/listener.
No port scan: this only observes a child process launched by the current test user.
"""
import argparse,hashlib,json,os,pathlib,subprocess,tempfile
def main():
 p=argparse.ArgumentParser();p.add_argument('game',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();exe=a.game.resolve();src=exe.read_bytes()
 tree=subprocess.check_output(['cargo','tree','--offline','--locked','-p','aero-app','--no-default-features','--features','shipping,desktop','-e','normal'],text=True)
 if any(x in tree for x in ('aero-dev v','aero-verification v')):raise RuntimeError('dev dependency in shipping graph')
 # Include source-level RPC names and namespaced failure codes that only the
 # authoring service implements; generic words like "step" can be in normal UI.
 keys=[b'aero_play',b'notifications/initialized',b'promotion-destination-not-configured',b'AEROK3\x01\x14']
 hits=[k.decode(errors='replace')for k in keys if k in src]
 if hits:raise RuntimeError('dev-only verb in player image: '+str(hits))
 with tempfile.TemporaryDirectory(prefix='aero-shipping-isolation-')as s:
  codes={}
  for args in (['author','cli'],['--dev-stdio'],['mcp'],['serve']):
   r=subprocess.run([str(exe),*args],cwd=s,input=b'{"jsonrpc":"2.0","id":1,"method":"initialize"}\n',stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=3);codes[' '.join(args)]=r.returncode
   if r.returncode==0 or b'"jsonrpc"' in r.stdout:raise RuntimeError('shipping accepted dev entry point')
  # Try a valid typed, bounded rule edit rather than an invalid option or file.
  rules=json.loads((pathlib.Path(__file__).resolve().parents[1]/'rules/adventure.v1.json').read_text());rules['use_radius_mm']=1200
  plan=pathlib.Path(s)/'new-authored-rules.json';plan.write_text(json.dumps([{'before_tick':1,'expected_revision':1,'rules':rules}]))
  render_out=pathlib.Path(s)/'should-not-exist';attempt=subprocess.run([str(exe),'adventure-demo','--edits',str(plan),'--until','2','--out',str(render_out)],cwd=s,capture_output=True,timeout=10);codes['adventure-demo --edits (valid local file)']=attempt.returncode
  if attempt.returncode==0 or render_out.exists() or b'controlled edits require separate development build' not in attempt.stderr:raise RuntimeError('shipping did not refuse a valid author edit at the deployment boundary: '+repr(attempt.stderr[-250:]))
  normal=subprocess.run([str(exe),'demo','--ticks','3'],cwd=s,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=20,check=True)
  state=json.loads(normal.stdout.splitlines()[-1]);assert state['tick']==3
 report={'status':'pass','scope':'negative feature graph, forbidden binary strings/entrypoints, and genuine ordinary 3-tick play. Not exhaustive OS-wide network analysis.','sha256':hashlib.sha256(src).hexdigest(),'bytes':len(src),'dev_modules_in_shipping_tree':False,'attempted_entrypoints':codes,'ordinary_tick':3}
 a.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
