"""Independent verification of local game-host lifecycle; no runtime provider or network involved."""
import argparse,hashlib,io,json,os,pathlib,selectors,subprocess,tempfile,time
from PIL import Image
import base64

def check(c,msg):
    if not c:raise ValueError(msg)

def inspect(proc):
    pid=pathlib.Path('/proc')/str(proc.pid)
    own=set()
    for d in (pid/'fd').iterdir():
        try:s=os.readlink(d)
        except FileNotFoundError:continue
        if s.startswith('socket:['):own.add(s[8:-1])
    tcp_listeners={}
    for k in ('tcp','tcp6'):
        links=[l.split() for l in (pid/'net'/k).read_text().splitlines()[1:]]
        tcp_listeners[k]=sum(1 for row in links if row[3]=='0A' and row[9] in own)
    return tcp_listeners

def drive(exe,role,transport):
    raw=[];sample=[];i=0
    with tempfile.TemporaryDirectory(prefix='aero-followup-peer-') as clean, subprocess.Popen(
        [str(exe),role,transport],cwd=clean,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL
    ) as w:
        poll=selectors.DefaultSelector();poll.register(w.stdout,selectors.EVENT_READ)
        wire_in=wire_out=0
        def send(v,reply=True):
            nonlocal wire_in,wire_out
            line=json.dumps(v,separators=(',',':')).encode()+b'\n'
            w.stdin.write(line);w.stdin.flush();wire_in+=len(line)
            if not reply:return None
            check(poll.select(timeout=5),'private author process emitted no bounded response')
            out=w.stdout.readline(400001);wire_out+=len(out)
            check(0<len(out)<=400000 and out.endswith(b'\n'),'reply missing or too large')
            sample.append(inspect(w))
            return json.loads(out)
        def core(verb,**kw):
            nonlocal i
            i+=1;p={'v':1,'id':i,'op':{'verb':verb,**kw}}
            if transport=='mcp':
                r=send({'jsonrpc':'2.0','id':i,'method':'tools/call','params':{'name':'aero_play','arguments':p}})
                check(r.get('id')==i,'wrong envelope id')
                t,*extra=r['result']['content'];row=json.loads(t['text'])
                if extra:
                    check(len(extra)==1 and extra[0]['type']=='image','unexpected attachment')
                    row['result']['data']=extra[0]['data']
            else:row=send(p)
            check(row.get('id')==i,'wrong operation id')
            raw.append((verb,row['status'],row.get('code')))
            return row
        if transport=='mcp':
            h=send({'jsonrpc':'2.0','id':-1,'method':'initialize','params':{'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'E-independent','version':'1'}}})
            check(h['result']['protocolVersion']=='2025-06-18','bad init')
            send({'jsonrpc':'2.0','method':'notifications/initialized'},reply=False)
        private={k:core(k,**(p)) for k,p in [('inspect',{'key':'lobby.fog/density'}),('edit',{'change':{'verb':'stage','base':1,'fog_milli':70}}),('replay',{})]}
        if role=='player':check(all(v['status']=='error' and v['code']=='forbidden' for v in private.values()),'player saw privileged data')
        else:
            check(private['inspect']['status']=='ok' and private['edit']['status']=='ok','author missing tested permissions')
        before=core('observe')['result']
        check(core('hold',key='right',down=True)['status']=='ok' and core('step',ticks=3,pulse=None)['status']=='ok','ordinary input refused')
        after=core('observe')['result']; check(core('release')['status']=='ok','ordinary release refused')
        for frame,t in ((before,0),(after,3)):
            check(frame['proof']=='completed-frame' and frame['camera']=='player' and int(frame['tick'])==t,'wrong frame provenance')
            data=base64.b64decode(frame['data'],validate=True);check(len(data)==frame['byte_count'] and len(data)<=262144,'bad image length')
            with Image.open(io.BytesIO(data)) as image:
                check(image.format=='PNG' and image.size==(240,136),'bad PNG');image.load()
        check(before['data']!=after['data'] and before['context']==after['context'],'frozen or drifting view')
        poll.close();w.stdin.close();exit_code=w.wait(timeout=5)
        check(exit_code==0 and all(not any(s.values()) for s in sample),'listener or unsafe exit')
    return {'role':role,'transport':transport,'ops':raw,'wire_in':wire_in,'wire_out':wire_out,'tcp_listener_samples':len(sample),'observed_tcp_listeners':0,
            'session':before['context']['session'],'frames':[hashlib.sha256(base64.b64decode(r['data'])).hexdigest() for r in (before,after)]}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('exe',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
    runs=[drive(a.exe.resolve(),role,transport) for role in ('player','author') for transport in ('cli','mcp')]
    check(len({r['session']for r in runs})==4 and all(r['frames']==runs[0]['frames']for r in runs),'transport identity/frames mismatch')
    a.out.write_text(json.dumps({'scope':'locally launched game-child TCP/TCP6 listener samples only; not universal networking proof or a player/model trial',
       'binary':hashlib.sha256(a.exe.read_bytes()).hexdigest(),'runs':runs},indent=2)+'\n')
    print('four local sessions; paired CLI/MCP visible pixels and permission boundaries; no listeners observed')
