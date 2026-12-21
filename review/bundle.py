"""First-party local-only annotation/replay bundles. Does not install, upload or execute bundle code."""
import argparse,base64,hashlib,io,json,pathlib,re,subprocess,tempfile,zipfile
from PIL import Image
ROOT=pathlib.Path(__file__).resolve().parents[1]
PINNED_TICKS=(41,59,66,80);START=40;END=80;MAX=32*1024**2
MEMBERS={'checkpoint.json','input.tsv','annotations.json','events.ndjson','capture.webm','review.html',*(f'frame-{t}.png'for t in PINNED_TICKS)}
def sha(b):return hashlib.sha256(b).hexdigest()
def bytes_(p):return pathlib.Path(p).read_bytes()
def canonical(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=True).encode()
def call(app,*args):
 r=subprocess.run([str(app),'demo',*map(str,args)],stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=25,check=False)
 if r.returncode:raise ValueError('runtime refused requested state: '+r.stderr[-400:].decode(errors='replace'))
 return json.loads(r.stdout.splitlines()[-1])
def png(ppm):
 with Image.open(ppm)as im:
  if im.format!='PPM' or not (16<=im.width<=4096 and 16<=im.height<=4096):raise ValueError('wrong render')
  b=io.BytesIO();im.save(b,format='PNG');return b.getvalue()
def show(frames,notes,webm):
 cfg=base64.b64encode(canonical({'frames':[(t,base64.b64encode(frames[t]).decode())for t in PINNED_TICKS],'notes':notes,'movie':base64.b64encode(webm).decode()})).decode()
 return bytes_(pathlib.Path(__file__).with_name('viewer.html')).replace(b'@@CONFIG@@',cfg.encode())
def create(app,out,input_file=None):
 app=app.resolve();image=bytes_(app);exe=sha(image)
 with tempfile.TemporaryDirectory(prefix='aero local recording ')as s:
  d=pathlib.Path(s);app=d/'pinned-game';app.write_bytes(image);app.chmod(0o700);ck=d/'checkpoint.json';src=input_file if input_file is not None else ROOT/'scenarios/lobby-normal.tsv';pre=call(app,'--input',src,'--ticks',START,'--save',ck)
  if pre['tick']!=START:raise ValueError('invalid checkpoint tick')
  data={'checkpoint.json':bytes_(ck),'input.tsv':bytes_(src)};tr=d/'events.ndjson';final=call(app,'--load',ck,'--ticks',END-START,'--trace',tr);events=[json.loads(x)for x in bytes_(tr).splitlines()]
  if [r['tick']for r in events]!=list(range(START+1,END+1)):raise ValueError('event gap')
  data['events.ndjson']=bytes_(tr);frames={}
  for t in range(START+1,END+1):
   f=d/f'f-{t-START:03d}.ppm';row=call(app,'--load',ck,'--ticks',t-START,'--capture',f,'--at',t)
   if row['hash']!=events[t-START-1]['hash']:raise ValueError('capture diverged from separate normal run')
   if t in PINNED_TICKS:frames[t]=png(f);data[f'frame-{t}.png']=frames[t]
  webm=d/'capture.webm'
  subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-y','-threads','1','-framerate','60','-start_number','1','-i',str(d/'f-%03d.ppm'),'-c:v','libvpx-vp9','-threads','2','-pix_fmt','yuv420p','-crf','30','-b:v','0','-an',str(webm)],check=True,timeout=60)
  data['capture.webm']=bytes_(webm)
  notes=[{'tick':59,'asset':'lobby.valve','source':'src/lobby.aero','text':'Observe the valve after normal interaction.','camera':'player'},{'tick':66,'asset':'lobby.target','source':'src/lobby.aero','text':'Compare the target and prior swing before proposing timing changes.','camera':'player'}]
  if input_file is not None:notes=[{'tick':66,'asset':'unassigned','source':None,'text':'Mark what you can observe; recorded file provenance and the actual affected asset require review.','camera':'player'}]
  data['annotations.json']=canonical(notes);data['review.html']=show(frames,notes,data['capture.webm'])
  headers=json.loads(data['checkpoint.json'])['payload']
  desc={'version':1,'scenario':'standalone-lobby','mode':'ordinary-regression' if input_file is None else 'ordinary-recorded-input-unverified-origin','start':START,'end':END,'input_hz':60,'camera':'player','origin':'offscreen','pause':'viewer only; recorded ticks unchanged','audio':'not-recorded','human_approval':None,'asset':notes[-1]['asset'],'approved_build_sha256':exe,'content':headers['content'],'profile':headers['profile'],'start_hash':pre['hash'],'end_hash':final['hash'],'hashes':{k:sha(v)for k,v in sorted(data.items())},'recording':'40 consecutive real frames, exact checkpoint replay per frame, matched against a separate 40-tick normal replay; no continuous-window or audio claim'}
  assert set(data)==MEMBERS
  out.parent.mkdir(parents=True,exist_ok=True)
  with zipfile.ZipFile(out,'x',zipfile.ZIP_DEFLATED)as z:
   for k,v in sorted(data.items()):z.writestr(k,v)
   z.writestr('manifest.json',canonical(desc))
  print(json.dumps({k:desc[k]for k in ('start','end','end_hash','audio','human_approval','approved_build_sha256')}))
def read(bundle,app):
 if bundle.stat().st_size>MAX:raise ValueError('bundle too large')
 with zipfile.ZipFile(bundle)as z:
  info=z.infolist()
  if len(info)!=len(MEMBERS)+1 or {i.filename for i in info}!=MEMBERS|{'manifest.json'} or sum(i.file_size for i in info)>MAX:raise ValueError('member/size mismatch')
  d={i.filename:z.read(i)for i in info}
 m=json.loads(d.pop('manifest.json'))
 if m.get('version')!=1 or m.get('approved_build_sha256')!=sha(bytes_(app)):raise ValueError('wrong build')
 if m.get('hashes')!={k:sha(v)for k,v in sorted(d.items())}:raise ValueError('digest mismatch')
 if m.get('audio')!='not-recorded' or 'human_approval' not in m or m['human_approval'] is not None:raise ValueError('unsupported audio or approval claim')
 if m['mode'] not in ('ordinary-regression','ordinary-recorded-input-unverified-origin') or m['camera']!='player' or m['origin']!='offscreen' or m['start']!=START or m['end']!=END:raise ValueError('unexpected review mode/interval')
 return m,d
def restore(bundle,app):
 m,d=read(bundle,app);events=[json.loads(x) for x in d['events.ndjson'].splitlines()]
 with tempfile.TemporaryDirectory(prefix='aero independent restore ')as s:
  s=pathlib.Path(s);ck=s/'state';ck.write_bytes(d['checkpoint.json']); rows=s/'r'
  # Do not merely trust the manifest's digest list: independent control replay must
  # reconstruct the exact starting checkpoint, including queued future input.
  inputs=s/'input.tsv';inputs.write_bytes(d['input.tsv']);fresh=s/'checkpoint-new.json'
  pre=call(app.resolve(),'--input',inputs,'--ticks',START,'--save',fresh)
  if pre['hash']!=m['start_hash'] or bytes_(fresh)!=d['checkpoint.json']:raise ValueError('input does not reconstruct checkpoint')
  r=call(app.resolve(),'--load',ck,'--ticks',END-START,'--trace',rows)
  if r['hash']!=m['end_hash']or bytes_(rows)!=d['events.ndjson']:raise ValueError('changed restored trace')
  # Also reproduce a marked frame, not just the stored hash list.
  f=s/'a.ppm';state=call(app.resolve(),'--load',ck,'--ticks',66-START,'--capture',f,'--at',66)
  if state['hash']!=events[66-START-1]['hash'] or sha(png(f))!=m['hashes']['frame-66.png']:raise ValueError('marked frame changed')
  print(json.dumps({'status':'pass','restored_ticks':END-START,'annotated_tick':66,'asset':m['asset'],'frame_sha256':m['hashes']['frame-66.png'],'human_approval':None,'audio':m['audio']}))
def view(bundle,app,output):
 # The transport integrity manifest is not an author signature. Never execute
 # arbitrary HTML from a received bundle; render with the installed template.
 _,d=read(bundle,app);frames={}
 for t in PINNED_TICKS:
  data=d[f'frame-{t}.png']
  with Image.open(io.BytesIO(data)) as im:
   if im.format!='PNG' or not(1<=im.width<=4096 and 1<=im.height<=4096):raise ValueError('unexpected image')
   im.verify()
  frames[t]=data
 notes=json.loads(d['annotations.json'])
 if not isinstance(notes,list) or len(notes)>128:raise ValueError('annotation limit')
 if not d['capture.webm'].startswith(bytes.fromhex('1a45dfa3')):raise ValueError('expected WebM recording')
 with output.open('xb')as f:f.write(show(frames,notes,d['capture.webm']))
 print('Saved trusted local viewer, no network or source modifications: '+output.name)
if __name__=='__main__':
 a=argparse.ArgumentParser(description=__doc__);a.add_argument('op',choices=('record','restore','view'));a.add_argument('app',type=pathlib.Path);a.add_argument('bundle',type=pathlib.Path);a.add_argument('--input',type=pathlib.Path,help='normal tick/action/edge TSV from the desktop recorder; no authorship/discovery inferred');a.add_argument('--viewer',type=pathlib.Path,help='fresh output site for view (required)');v=a.parse_args()
 if v.op=='record':create(v.app,v.bundle,v.input)
 elif v.op=='restore':restore(v.bundle,v.app)
 elif v.viewer:view(v.bundle,v.app,v.viewer)
 else:a.error('view requires --viewer path-to-new.html')
