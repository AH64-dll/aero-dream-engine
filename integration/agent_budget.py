"""Local end-to-end timing. Each verified sample includes IPC, checks and pixel decode."""
import argparse,base64,hashlib,io,json,math,subprocess,time
from pathlib import Path
from PIL import Image

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("--legacy",action="store_true")
    a=p.parse_args()
    if not __debug__:
        raise SystemExit("assertions required")
    rows=[]
    for batch in range(10):
        with subprocess.Popen([a.binary.resolve(),"author","cli"],stdin=subprocess.PIPE,stdout=subprocess.PIPE) as proc:
            seq=0
            def call(verb,**fields):
                nonlocal seq
                seq+=1
                q={"id":seq,"v":1,"op":{"verb":verb,**fields}}
                proc.stdin.write(json.dumps(q).encode()+b'\n')
                proc.stdin.flush()
                raw=proc.stdout.readline(400000)
                r=json.loads(raw)
                assert r["id"]==seq and r["status"]=="ok",r
                return r["result"],len(raw)
            def edit(verb,**fields):
                return call("edit",change={"verb":verb,**fields})[0]
            def image():
                receipt,n=call("observe")
                data=base64.b64decode(receipt["data"],validate=True)
                im=Image.open(io.BytesIO(data))
                assert im.size==(240,136) and receipt["proof"]=="completed-frame"
                return hashlib.sha256(im.convert("RGB").tobytes()).hexdigest(),n
            try:
                before,_=image()
                marks={}
                for k in range(11):
                    base=k*2+1
                    t=time.perf_counter_ns()
                    tx=edit("stage",base=base,fog_milli=70 if k%2 else 90)["transaction"]
                    assert edit("apply",base=base,transaction=tx)["pixel_effect"]
                    after,n=image()
                    assert before!=after
                    elapsed=time.perf_counter_ns()-t
                    if not a.legacy:
                        t=time.perf_counter_ns()
                        probe,b=call("probe")
                        delta=time.perf_counter_ns()-t
                        assert probe["digest"]==after and probe["context"]["generation"]==base+1
                        marks={"probe_us":delta/1000,"probe_bytes":b}
                    edit("revert",base=base+1,transaction=tx)
                    assert image()[0]==before
                    if k:
                        rows.append({"batch":batch,"index":k,"fog_us":elapsed/1000,"image_bytes":n,"rgb":after,**marks})
            finally:
                proc.stdin.close()
                assert proc.wait(timeout=10)==0
    report={"build":hashlib.sha256(a.binary.read_bytes()).hexdigest(),"n":len(rows)}
    for name in ("fog_us","image_bytes","probe_us","probe_bytes"):
        vals=sorted(row[name] for row in rows if name in row)
        if vals:
            report[name]={str(q):vals[math.ceil(len(vals)*q/100)-1] for q in (50,95,99,100)}
    with a.output.open("x") as f:
        json.dump({"summary":report,"rows":rows},f,indent=2)
    print(json.dumps(report))

if __name__=="__main__":
    main()
