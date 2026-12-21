"""ASSISTED control only: an authored waypoint map and supplied starting pose, not discovery.
Executes normal controls in a separate player process; no score from acknowledgments or images alone."""
import json,pathlib,argparse,hashlib
from player_control import Stdio,one_macro
def run(host,out):
    cli=Stdio(host.resolve());out.mkdir(parents=True,exist_ok=False)
    # Fixed lobby checkpoint. Author supplies marked route around the east side of the pillar.
    supplied=[(2000,0),(2000,-3000)];pos=[0,0];chunks=[]
    def take(move,n,pulse=None):
        reason,imgs=one_macro(cli,move,n,pulse)
        last=imgs[-1][1];filename=f'{cli.tick:04}.png';(out/filename).write_bytes(last)
        chunks.append(dict(move=move,pulse=pulse,n=n,reason=reason,tick=cli.tick,image_sha256=hashlib.sha256(last).hexdigest()))
        if reason!='budget':raise RuntimeError('visual stop: refusing to assume waypoint reached')
    try:
        for x,z in supplied:
            for axis,(goal,positive,negative) in enumerate(((x,'right','left'),(z,'back','forward'))):
                diff=goal-pos[axis]
                if diff:take(positive if diff>0 else negative,abs(diff)//100);pos[axis]=goal
        take('none',1,'use');take('none',1,'attack');take('none',8)
    finally:cli.close()
    v=dict(access='assisted',origin='authored waypoints + known spawn',discovery=False,score=None,expected_waypoints_mm=supplied,observed_chunks=chunks)
    (out/'receipt.json').write_text(json.dumps(v,indent=2)+'\n');print(json.dumps(v))
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('host',type=pathlib.Path);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args();run(a.host,a.out)
