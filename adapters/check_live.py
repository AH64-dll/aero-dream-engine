"""Drive the real private development host with ordinary input via CLI and MCP.
This is a fixed regression, not fresh discovery. No source or evaluator data
goes to either player. A separate author run tests replay, never as player proof.
"""
import argparse, base64, hashlib, json, pathlib, subprocess
ROOT=pathlib.Path(__file__).resolve().parents[1]
def request(i,verb,**kw):return {"v":1,"id":i,"op":{"verb":verb,**kw}}
def route(ticks=80):
    events={}
    keys={"left","right","forward","back"};pulses={"interact":"use","attack":"attack","turn_left":"turn_left","turn_right":"turn_right","dash":"dash"}
    for line in (ROOT/"scenarios/lobby-normal.tsv").read_text().splitlines():
        if not line or line.startswith("#"):continue
        t,k,edge=line.split("\t");events.setdefault(int(t),[]).append((k,edge))
    requests=[];rid=0
    def add(verb,**kw):
        nonlocal rid
        rid+=1;requests.append(request(rid,verb,**kw))
    add("discover",topic=None,cursor=0,limit=4);add("inspect",key="lobby.valve")
    add("observe")
    for t in range(1,ticks+1):
        pulse=None
        for k,edge in events.get(t,[]):
            if k in keys:add("hold",key=k,down=edge=="down")
            elif k in pulses and edge=="down":pulse=pulses[k]
            elif k not in pulses:raise ValueError(k)
        add("step",ticks=1,pulse=pulse)
        if t in (18,59,66,ticks):add("observe")
    add("release");add("replay");return requests
def run(exe,transport,requests,args):
    reqs=[]
    if transport=="mcp":
        reqs=[{"jsonrpc":"2.0","id":-1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"seat-e","version":"1"}}},{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":-2,"method":"tools/list"}]
    for req in requests:
        reqs.append(req if transport=="cli" else {"jsonrpc":"2.0","id":req["id"],"method":"tools/call","params":{"name":"aero_play","arguments":req}})
    data="".join(json.dumps(q,separators=(",",":"))+"\n" for q in reqs).encode()
    proc=subprocess.run([str(exe),*args],input=data,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=120,check=False)
    if proc.returncode:raise RuntimeError(f"{transport} host exited {proc.returncode}: {proc.stderr[-500:]!r}")
    rows=[json.loads(line) for line in proc.stdout.splitlines()]
    if transport=="mcp":
        assert rows[0]["result"]["protocolVersion"]=="2025-06-18" and rows[1]["result"]["tools"][0]["name"]=="aero_play"
        unpack=[]
        for row in rows[2:]:
            txt,*assets=row["result"]["content"];r=json.loads(txt["text"])
            for asset in assets:
                if asset["type"]!="image":raise ValueError("unexpected asset")
                r["result"]["data"]=asset["data"]
            unpack.append(r)
        rows=unpack
    assert len(rows)==len(requests)
    trace=[];images=[]
    for req,response in zip(requests,rows):
        if response.get("id")!=req["id"]:raise RuntimeError("unmatched response")
        op=req["op"]["verb"]
        if op=="observe" and response["status"]=="ok":
            v=response["result"];p=base64.b64decode(v.pop("data"),validate=True)
            assert p[:8]==b"\x89PNG\r\n\x1a\n" and v["camera"]=="player" and len(p)==v["byte_count"]
            images.append({"tick":v["tick"],"sha256":hashlib.sha256(p).hexdigest(),"bytes":len(p),"origin":v["origin"]});v["image_sha256"]=images[-1]["sha256"]
        trace.append(response)
    return trace,{"wire_in":len(data),"wire_out":len(proc.stdout),"images":images}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("host",type=pathlib.Path);p.add_argument("--cli-args",nargs="+",default=["player","cli"]);p.add_argument("--mcp-args",nargs="+",default=["player","mcp"]);p.add_argument("--output",type=pathlib.Path,required=True);p.add_argument("--expect",choices=["pixels","headless"],default="pixels");a=p.parse_args()
    r=route();ct,c=run(a.host.resolve(),"cli",r,a.cli_args);mt,m=run(a.host.resolve(),"mcp",r,a.mcp_args)
    # Each launched private host has a different session. Preserve raw IDs as
    # evidence; normalize only this per-process nonce for outcome comparison.
    contexts={}
    for transport,tr in [("cli",ct),("mcp",mt)]:
        names=set()
        for x in tr:
            if isinstance(x.get("result"),dict) and "context" in x["result"]:
                c0=x["result"]["context"];names.add(c0["session"]);c0["session"]="<bound-session>"
        if names and len(names)!=1:raise RuntimeError("session changed inside a run")
        contexts[transport]=list(names)
    if contexts["cli"] and contexts["cli"]==contexts["mcp"]:raise RuntimeError("separate sessions aliased")
    if ct!=mt:raise RuntimeError("adapter outcome mismatch")
    for q,row in zip(r,ct):
        op=q["op"]["verb"]
        if op in ("inspect","replay"):assert row["status"]=="error" and row["code"]=="forbidden"
        elif op=="observe" and a.expect=="headless":assert row["status"]=="error" and row["code"]=="no-render"
        else:assert row["status"]=="ok",(q,row)
    if a.expect=="pixels":
        assert len(c["images"])==5 and len(set(x["sha256"] for x in c["images"]))>1,"missing or repeated frozen view"
    report={"status":"pass","scope":"fixed normal-input playback, not discovery or terminal outcome oracle","expect":a.expect,"requests_each":len(r),"cli":c,"mcp":m,"raw_sessions":contexts,"normalized_responses":ct}
    a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps({k:report[k] for k in ("status","scope","expect","requests_each")}))
if __name__=="__main__":main()
