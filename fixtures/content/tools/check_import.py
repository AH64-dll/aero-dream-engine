"""Repeatable independent content controls; Godot invocation consumes ORIGINAL files, not Rust's cooked arrays."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys,tempfile
from import_sceneart import run,parse_glb,png
def main():
 root=Path(__file__).resolve().parents[1];checked=root/'src/sceneart'
 with tempfile.TemporaryDirectory(prefix='aero-art-check-') as tmp:
  tmp=Path(tmp);out=tmp/'regenerated';subprocess.run([sys.executable,str(root/'tools/generate_sceneart.py'),str(out)],check=True)
  for f in checked.iterdir():assert (out/f.name).read_bytes()==f.read_bytes(),f
  got=tmp/'art.json';run(out,got);assert got.read_bytes()==(root/'cooked/sceneart.json').read_bytes()
  a=json.loads(got.read_text());l=a['lamp'];s=a['stack']
  assert len(l['positions'])==24 and len(l['indices'])==108 and l['joint_names']==['BaseJoint','FloatHead'] and l['key_times']==[0,0.5,1]
  assert l['albedo_linear']==[.08,.69,.55,1.] and l['roughness']==.25 and l['metallic']==.12 and l['positions'][19][0]<0 and l['positions'][19][2]<0
  assert len(s['layers'])==4 and (s['width'],s['height'])==(16,16)
  assert min(v[1] for v in l['positions'])==0 and abs(max(v[1] for v in l['positions'])-1.10)<1e-6
  assert a['valley']['cells'][0]['poi']['position']==[2,.1,-3] and a['valley']['cells'][1]['poi']['position']==[3,-.65,-13]
  print('Byte-identical original/recook SHA256',hashlib.sha256(got.read_bytes()).hexdigest(),'rig height 1.1 m, actual RGBA pixels per layer',[sum(px[3]>0 for px in layer) for layer in s['layers']])
  gs=shutil.which('godot')
  if gs:
   prj=tmp/'project';prj.mkdir();(prj/'project.godot').write_text('config_version=5\n[application]\nconfig/name="Source verification only"\n')
   result=subprocess.run([gs,'--headless','--path',str(prj),'--script',str(root/'tools/inspect_godot.gd'),'--',str(out)],check=True,text=True,capture_output=True)
   assert 'actual_godot_glb_mesh_vertices=24 rig_bones=2 clip_s=1.0' in result.stdout;print(result.stdout.strip())
  else: print('UNASSESSED independently importing source: Godot not installed')
  original=(out/'signal-lamp.glb').read_bytes();(out/'signal-lamp.glb').write_bytes(original[:-16])
  try:run(out,tmp/'invalid.json')
  except ValueError as e:assert 'source hash' in str(e);print('Unapproved source edit refused:',e)
  else:raise RuntimeError('bad source accepted')
  malformed=[(parse_glb,original[:16]),(png,(out/'garden-stack.png').read_bytes()[:16])]
  for fun,x in malformed:
   try:fun(x)
   except (ValueError,TypeError,KeyError,IndexError, __import__('struct').error):pass
   else:raise AssertionError('malformed source accepted')
if __name__=='__main__':main()
