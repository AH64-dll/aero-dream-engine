"""Independent K5 black-box contract cases; processes have one interpreter-side role."""
import argparse, json, pathlib, subprocess, sys
ROOT=pathlib.Path(__file__).resolve().parents[2]
CLI=ROOT/'dev'/'fixtures'/'protocol_v1.py'
def run(role, ops):
    packets=[{'protocol':1,'session':'F','request':f'f{i}',**op} for i,op in enumerate(ops)]
    p=subprocess.run([sys.executable,CLI,'--fixture-role',role,'--fixture-session','F'],input=''.join(json.dumps(x)+'\n' for x in packets),capture_output=True,text=True,check=True)
    results=[json.loads(x) for x in p.stdout.splitlines()]
    assert len(results)==len(ops)
    return results
if __name__=='__main__':
    login=run('player',[{'op':'action','action':'forward-down'},{'op':'inspect','key':'lobby.fog/density'},{'op':'discover','protocol':2},{'op':'observe'},{'op':'audit'}])
    auth=run('author',[{'op':'stage','base':1,'edits':[{'key':'lobby.fog/density','value':45}]},{'op':'apply','base':1,'tx':'t1'},{'request':'f1','op':'apply','base':1,'tx':'t1'},{'request':'f1','op':'apply','base':2,'tx':'t1'},{'op':'capture','revision':1,'tx':'t1'},{'op':'capture','revision':2,'tx':'t1'},{'op':'test','tx':'t1'},{'op':'promote','base':2,'tx':'t1'}])
    print(json.dumps({'player':login,'author':auth},sort_keys=True,indent=2))
    assert (login[0]['status']=='ok') and not (login[1]['status']=='ok') and not (login[2]['status']=='ok') and (login[3]['status']=='ok') and not (login[4]['status']=='ok')
    assert 'intent-only' in str(login[0]) and 'unassessed' in str(login[3])
    assert (auth[0]['status']=='ok') and (auth[1]['status']=='ok') and auth[1]==auth[2] and not (auth[3]['status']=='ok') and not (auth[4]['status']=='ok') and (auth[5]['status']=='ok') and (auth[6]['status']=='ok') and not (auth[7]['status']=='ok')
    for code,x in [('stale-capture',auth[4]),('proof-required',auth[7]),('unassessed',auth[5]),('unassessed',auth[6])]: assert code in str(x)
