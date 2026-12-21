"""Build a private ordinary-input witness for the staggered Lullaby test layout.
Only the playtest launcher belongs in front of a first-time tester.
"""
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import sys

lab = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=False)
fixture = Path("fixtures/gameplay/adventure/scripted-normal.csv")
original = [line.split(",", 1)[1] for line in fixture.read_text().splitlines()[1:]]
placements = {"bell":[-2700,-2900],"kite":[-1400,-1300],"top":[0,-3200],
              "doll":[1500,-1500],"moon":[2900,-3000]}
moves = [dict(id=name,x_mm=x,z_mm=z,snap_mm=100) for name,(x,z) in placements.items()]
changes = [dict(field="slam_warn_tick",value=55)]
checks = [dict(kind=k,count=n) for k,n in
          [("stamp",1),("unmade",15),("open",3),("hit",8),("defeated",1)]]
route = original[:527]
x=z=0
def walk(tx,tz):
    global x,z
    for axis,delta in enumerate((tx-x,tz-z)):
        assert delta%100==0
        velocity = 1 if delta>0 else -1
        cmd = f"{velocity},0,0,-" if axis==0 else f"0,{-velocity},0,-"
        route.extend([cmd]*(abs(delta)//100))
    x,z=tx,tz

for start,stop in [(659,722),(863,905),(1046,1331)]:
    for tx,tz in placements.values():
        walk(tx,tz+800)
        route.append("0,0,0,tune")
    route.append("0,0,0,swap")
    walk(0,-4100)
    route.extend(original[start-1:stop])

def save(name,commands):
    path=out/name
    path.write_text("tick,side,forward,turn,action\n"+"".join(f"{n},{c}\n" for n,c in enumerate(commands,1)))
    return path

def run(args,*requests):
    proc=subprocess.run([lab,*args],input="".join(json.dumps(q)+"\n" for q in requests),
                        stdout=subprocess.PIPE,text=True,check=True)
    rows=[json.loads(s) for s in proc.stdout.splitlines()]
    assert len(rows)==len(requests) and all(r["ok"] for r in rows),rows
    return [r["result"] for r in rows]

witness=save("route.csv",route)
project=out/"project"
project.mkdir()
args=["--project",project,witness]
edit=dict(op="trial",base=1,moves=moves,set=changes,checks=checks)
verify=dict(op="verify",checks=checks)
dry,commit,first,rules=run(args,edit,dict(edit,commit=True),verify,dict(op="rules"))
assert dry["candidate"]==commit["candidate"]==first["hash"]
assert first["final"]["area"]=="broken-sky" and first["final"]["stamps"]==1
assert run(args,verify)[0]==first
rule_file=out/"rules.json"
rule_file.write_text(json.dumps(rules,indent=2))
assert run([witness,rule_file],verify)[0]==first
negative={}
for name,commands in [("old-route",original),("no-attack",[c.replace("attack","-") for c in route]),
                      ("four-toy",[c if not c.endswith("tune") or sum(i.endswith("tune") for i in route[:n+1])%5
                                     else "0,0,0,-" for n,c in enumerate(route)])]:
    result=run([save(name+".csv",commands),rule_file],dict(op="verify",checks=[dict(kind="stamp",count=0)]))[0]
    negative[name]=result["events"]
    assert result["final"]["stamps"]==0
assert not negative["four-toy"].get("open") and not negative["no-attack"].get("hit")
record={"scope":"Scripted reachability only. Independent human checks pending.",
        "verification":first,"negative":negative,
        "files":{p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in [witness,rule_file,lab]}}
(out/"result.json").write_text(json.dumps(record,indent=2))
print("PASS ordinary route",len(route),"ticks",first["events"])
print("PASS old route, missing attack and four-toy controls")
