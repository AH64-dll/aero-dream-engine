"""Exercise the actual NDJSON host, including refusals and clean process recovery."""
from pathlib import Path
import argparse, json, subprocess, time
from contextlib import contextmanager

@contextmanager
def connect(cmd):
    with subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as p:
        def send(op,valid=True,**kw):
            q=json.dumps(dict(op=op,**kw))
            p.stdin.write(q+'\n')
            p.stdin.flush()
            r=json.loads(p.stdout.readline())
            assert r['ok']==valid,(q,r)
            return r
        try:
            yield send
        finally:
            p.stdin.close()
            assert p.wait(timeout=10)==0

def main():
    args=argparse.ArgumentParser(description=__doc__)
    args.add_argument("binary",type=Path)
    args.add_argument("out",type=Path)
    a=args.parse_args()
    if not __debug__:
        raise SystemExit('assertions required')
    a.out.mkdir(parents=True,exist_ok=False)
    exe=a.binary.resolve()
    checks=[dict(kind=k,count=n) for k,n in [('stamp',1),('open',3),('hit',8),('valve',3),('memory',6)]]
    with connect([exe]) as ask:
        caps=ask('help')['result']
        ask('verify',False,checks=[dict(kind='stmap',count=0)])
        orig=ask("verify",checks=checks)['result']
        assert sum(orig['events'].values())==71
        assert caps['ticks']==1331
        for t in (0,1,119,120,121,660,1331):
            assert ask('scene',at=t)['result']['state']['tick']==t
        ask('scene',False,at=1332)
        ask('scene',False,at=2,unknown=1)
        ask('bad',False,text='x'*20000)
        ask('trial',False,base=1,set=[dict(field='hit_begin',value=12)],commit=True)
        ask('trial',False,base=1,moves=[dict(id='unknown',x_mm=1,z_mm=2)],commit=True)
        # Block an unreachable interaction without publishing the failed transaction.
        bad=ask('trial',False,base=1,moves=[dict(id='bell',x_mm=3800,z_mm=500)],checks=checks,commit=True)
        assert bad["revision"]==1 and "x_mm outside room" in bad["error"]
        # Valid footprint, but impossible to tune from the supplied player trace.
        bad=ask('trial',False,base=1,moves=[dict(id='bell',x_mm=3500,z_mm=200)],checks=checks,commit=True)
        assert bad['revision']==1 and 'observed' in bad['error']
        assert ask('verify',checks=checks)['result']==orig
        move=[dict(id='bell',x_mm=-2070,z_mm=-2450,snap_mm=50)]
        trial=dict(base=1,moves=move,set=[dict(field='slam_warn_tick',value=65)],checks=checks)
        dry=ask('trial',**trial)
        assert dry['revision']==1
        frame=lambda:ask('frame',at=530)['result'] if caps['frame'] else {}
        f0=frame()
        commit=ask('trial',**trial,commit=True)
        f1=frame()
        assert commit['revision']==2 and commit['result']['candidate']==dry['result']['candidate']
        assert commit['result']['first_difference']['after']['kind']=='warn'
        if f0:
            assert f0['rgba8']!=f1['rgba8'] and f0['rule']!=f1['rule']
        assert ask("trial",False,**trial,commit=True)["error"]=="stale-base"
        assert ask('undo',base=2)['result']['hash']==orig['hash']
        again=frame()
        if again:
            assert again["project_revision"]==3 and again==dict(f0,project_revision=3)
        assert ask('redo',base=3)['result']['hash']==commit['result']['candidate']
        again=frame()
        if again:
            assert again["project_revision"]==4 and again==dict(f1,project_revision=4)
        edited=ask('verify',checks=checks)['result']
        rules=ask('rules')['result']
        assert rules['placements']['bell']==[-2050,-2450]
        (a.out/'edits.json').write_text(json.dumps(ask('export')['result']))
        rules_file=a.out/'rules.json'
        rules_file.write_text(json.dumps(rules))
        assert ask('events',kind='warn')['result']['rows'][0]['tick']==592
    route=Path(__file__).resolve().parents[1]/'fixtures/gameplay/adventure/scripted-normal.csv'
    with connect([exe,route,rules_file]) as fresh:
        assert fresh('verify',checks=checks)['result']==edited
        durations=[]
        for _ in range(100):
            t=time.perf_counter_ns()
            assert fresh('verify',checks=checks)['result']==edited
            durations.append((time.perf_counter_ns()-t)/1000)
    summary=dict(capabilities=caps,original=orig,edited=edited,baseline_frame=f0,edited_frame=f1,
                 replay_us=durations,replay_p95_us=sorted(durations)[94],failed_control=bad)
    (a.out/'report.json').write_text(json.dumps(summary,indent=2))
    print('PASS lab',summary['replay_p95_us'],f0.get('driver'))

if __name__=='__main__':
    main()
