"""Bounded player client for a real K5 stdio game. Only ordinary buttons and public rendered pixels.
No access to evaluator streams, target transforms, or authoring verbs; CLI exposes no arbitrary command."""
import argparse, base64, hashlib, io, json, os, pathlib, selectors, subprocess, time
from PIL import Image
MOVES={'forward','back','left','right'}
PULSES={'use','attack','turn_left','turn_right','dash','interrupt'}
class Stdio:
    def __init__(self,exe):
        self.proc=subprocess.Popen([str(exe),'player','cli'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
        self.session=None;self.id=0;self.tick=0;self.rx=b'';self.sel=selectors.DefaultSelector();self.sel.register(self.proc.stdout,selectors.EVENT_READ)
    def op(self,verb,**kwargs):
        # Deliberate strict whitelist even if accidental role substitution happened upstream.
        if verb not in ('hold','step','release','observe'):raise ValueError('not an ordinary-player verb')
        self.id+=1; msg=dict(v=1,id=self.id,op=dict(verb=verb,**kwargs));f=self.proc.stdin;f.write(json.dumps(msg).encode()+b'\n');f.flush()
        deadline=time.monotonic()+4
        while b'\n' not in self.rx:
            if len(self.rx)>370_000 or not self.sel.select(max(0,deadline-time.monotonic())):raise RuntimeError('reply-too-large-or-timeout')
            block=os.read(self.proc.stdout.fileno(),65536)
            if not block:raise RuntimeError('engine-exited')
            self.rx+=block
        line,self.rx=self.rx.split(b'\n',1)
        r=json.loads(line)
        if r.get('status')!='ok' or r.get('id')!=self.id:raise RuntimeError(r.get('code','bad-response'))
        return r['result']
    def frame(self):
        f=self.op('observe')
        if f.get('origin') not in ('displayed','offscreen') or f.get('camera')!='player' or int(f.get('tick',-1))!=self.tick:raise RuntimeError('stale/unverified viewpoint')
        if f.get('mime')!='image/png' or f.get('truncated') is not False or f.get('proof')!='completed-frame':
            raise RuntimeError('unverified capture format or provenance')
        ctx=f.get('context',{})
        if not all(isinstance(ctx.get(k),str) and 0<len(ctx[k])<=128 for k in ('session','build','content','rule','shader')) or ctx.get('generation')!=int(f['generation']):
            raise RuntimeError('unbound capture context')
        session=getattr(self,'session',None)
        if session is not None and session!=ctx['session']: raise RuntimeError('changed capture session')
        self.session=ctx['session']
        data=base64.b64decode(f['data'],validate=True)
        if not 0<len(data)<=262144 or len(data)!=f['byte_count']:raise RuntimeError('unverified frame size')
        if not data.startswith(b'\x89PNG\r\n\x1a\n'):raise RuntimeError('not a PNG')
        im=Image.open(io.BytesIO(data))
        if im.format!='PNG' or not(0<im.width<=2048 and 0<im.height<=2048):raise RuntimeError('invalid PNG or frame dimensions')
        im.verify();im=Image.open(io.BytesIO(data));im.load()
        return data,tuple(im.convert('L').resize((16,9),Image.Resampling.BOX).tobytes())
    def close(self):
        try:self.op('release')
        except (ValueError,RuntimeError,BrokenPipeError):pass
        self.sel.close();self.proc.stdin.close()
        try:self.proc.wait(timeout=2)
        except subprocess.TimeoutExpired:self.proc.terminate();self.proc.wait(timeout=1)
def one_macro(cli,move,n,pulse=None,guard=True):
    if not 1<=n<=60 or move not in MOVES|{'none'} or pulse not in PULSES|{None}:raise ValueError('bad macro')
    if move!='none':cli.op('hold',key=move,down=True)
    captures=[];reason='budget';last=None;unchanged=0
    try:
        while n>0:
            step=min(n,4);r=cli.op('step',ticks=step,pulse=pulse);pulse=None;cli.tick+=step
            if int(r['tick'])!=cli.tick:raise RuntimeError('unexpected simulation tick')
            data,thumb=cli.frame();captures.append((cli.tick,data));n-=step
            if last is not None and guard:
                delta=sum(abs(a-b) for a,b in zip(thumb,last))/(255*len(thumb))
                unchanged=unchanged+1 if delta<.0015 and move!='none' else 0
                if unchanged>=2:reason='no-visible-progress';break
                if delta>.22:reason='scene-change';break
            last=thumb
    finally:cli.op('release')
    return reason,captures
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('exe',type=pathlib.Path);p.add_argument('--out',required=True,type=pathlib.Path);p.add_argument('--move',choices=sorted(MOVES|{'none'}),default='forward');p.add_argument('--ticks',type=int,default=20);p.add_argument('--pulse',choices=sorted(PULSES));a=p.parse_args();a.out.mkdir(parents=True,exist_ok=False)
    cli=Stdio(a.exe.resolve())
    try:
        reason,frames=one_macro(cli,a.move,a.ticks,a.pulse)
        record={'access':'ordinary','discovery':False,'stop':reason,'frames':[]}
        for tick,data in frames:
            name=f'view-{tick:05}.png';(a.out/name).write_bytes(data);record['frames'].append({'tick':tick,'file':name,'sha256':hashlib.sha256(data).hexdigest()})
        (a.out/'observations.json').write_text(json.dumps(record,indent=2));print(json.dumps(record))
    finally:cli.close()
if __name__=='__main__':main()
