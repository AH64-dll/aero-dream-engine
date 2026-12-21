"""Exercise the actual local renderer/transaction workflow, not canned receipts."""
import argparse
import hashlib
import json
import pathlib
import subprocess

def run(host, transport):
    requests = []
    names = []
    def op(name, verb, **kwargs):
        i = len(names)+1
        names.append(name)
        p = {'v':1,'id':i,'op':{'verb':verb,**kwargs}}
        requests.append(p if transport=='cli' else {'jsonrpc':'2.0','id':i,'method':'tools/call','params':{'name':'aero_play','arguments':p}})
    def edit(name, verb, **kwargs):
        op(name,'edit',change={'verb':verb,**kwargs})
    edit('stage-one','stage',base=1,fog_milli=70)
    edit('stage-pending','stage',base=1,sword_start=6)
    edit('apply-one','apply',base=1,transaction=1)
    edit('compare-active','compare',transaction=1)
    edit('compare-pending','compare',transaction=2)
    edit('refuse-stale','apply',base=1,transaction=2)
    edit('revert-one','revert',base=2,transaction=1)
    edit('compare-reverted','compare',transaction=1)
    edit('stage-new','stage',base=3,fog_milli=85)
    edit('apply-new','apply',base=3,transaction=3)
    edit('compare-old-while-new-active','compare',transaction=1)
    edit('compare-new','compare',transaction=3)
    op('inspect-declared-valve','inspect',key='lobby.valve')
    prefix = [] if transport == 'cli' else [
       {'jsonrpc':'2.0','id':'open','method':'initialize','params':{'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'proof-scope','version':'1'}}},
       {'jsonrpc':'2.0','method':'notifications/initialized'},
    ]
    raw=b''.join(json.dumps(o).encode()+b'\n' for o in prefix+requests)
    done=subprocess.run([host,'author',transport],input=raw,capture_output=True,timeout=60,check=True)
    out=[json.loads(l) for l in done.stdout.splitlines()]
    if transport=='mcp':
        assert out[0]['id']=='open' and out[0]['result']['protocolVersion']=='2025-06-18'
        out=[json.loads(r['result']['content'][0]['text']) for r in out[1:]]
    assert [r['id'] for r in out] == list(range(1,len(names)+1))
    return dict(zip(names,out,strict=True))

def verdict(out):
    # Unrelated edits do not share receipts even with identical frame context.
    assert out['refuse-stale']['status']=='error' and out['refuse-stale']['code']=='stale-base'
    assert out['refuse-stale']['retained_generation']=='2'
    for name in ('compare-active','compare-new'):
        s=out[name]['result']
        assert s['active'] and s['pixel_effect'] and not s['new_hit'], (name,s)
    assert out['revert-one']['result']['generation']==3
    active=[out[k]['result']['generation'] for k in ('compare-active','compare-reverted','compare-new')]
    assert active==[2,3,4],active
    for name in ('compare-pending','compare-reverted','compare-old-while-new-active'):
        s=out[name]['result']
        assert not s['active']
        if s['pixel_effect'] or s['new_hit']:
            raise AssertionError((name, 'inactive transaction inherited evidence', s))
    v=out['inspect-declared-valve']['result']
    assert set(v)=={'id','source','line'} and v['id']=='lobby.valve'
    assert v['source']=='src/lobby.aero' and v['line']>0,v
    return 'pass'

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('host',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
    cli=run(a.host.resolve(),'cli');mcp=run(a.host.resolve(),'mcp');assert cli==mcp,'transport diagnostics differ'
    out={'binary_sha256':hashlib.sha256(a.host.read_bytes()).hexdigest(),'transport_matches':True,'requests_each':len(cli),'receipts':cli}
    try:
        out['status']=verdict(cli)
    except AssertionError as ex:
        out['status']='fail';out['finding']=str(ex);raise
    finally:
        a.out.write_text(json.dumps(out,indent=2)+'\n')
    print('actual fog render evidence is attached to the active transaction only on CLI and MCP')
