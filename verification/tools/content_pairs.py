"""Held content-edit equivalence, uses full ordinary-input game and distinct G/G+ author paths.
With a native display pass --frames for actual per-arm PNGs (31 fixed-frame observations).
Headless verifies bounds/IDs/ordinary events, never claims pixel parity or discovery.
"""
import argparse,csv,hashlib,json,math,subprocess,sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("rust_dev",type=Path)
parser.add_argument("out",type=Path)
parser.add_argument("--frames",action="store_true")
args=parser.parse_args()
out=args.out.resolve()
out.mkdir(parents=True,exist_ok=False)
baseline=ROOT/"baselines/tooling/godot_adventure.py"
profile=json.loads((ROOT/"fixtures/content/src/scene-profile.json").read_text())
decor=json.loads((ROOT/"fixtures/content/src/held-decor.json").read_text())
chair_ids={v["id"] for v in decor["secondary_chair"]}

def write(path,obj):
    path.write_text(json.dumps(obj,indent=2)+"\n")
    return path

def read(path):
    return json.loads(path.read_text())

def cmd(d,name,*items,expect=0):
    with (d/(name+".log")).open("w") as f:
        result=subprocess.run(list(map(str,items)),cwd=ROOT,stdout=f,stderr=subprocess.STDOUT,timeout=360)
    assert result.returncode==expect,(name,result.returncode,(d/(name+".log")).read_text()[-1800:])

source=list(csv.reader((ROOT/"fixtures/gameplay/adventure/scripted-normal.csv").open()))
header=source.pop(0)
unlock=113;drain=137;neighborhood=322;broken=1280
observe=[unlock,115,132,drain,neighborhood,broken,broken+24]
rows=source[:broken]+[[str(i),"1","0","0","-"] for i in range(broken+1,broken+25)]
assert rows[131]==["132","0","1","0","-"]
rows[131][-1]="interact" # 800mm from the drain, intentionally between 700 and 850.
assert rows[136][-1]=="interact"

tape=out/"ordinary.csv"
with tape.open("w") as f:
    w=csv.writer(f,lineterminator="\n");w.writerow(header);w.writerows(rows)
tape_sha=hashlib.sha256(tape.read_bytes()).hexdigest()
scan=[str(x) for x in observe]
rust=out/"R"
cmd(out,"rust",args.rust_dev.resolve(),"adventure-demo","--input",tape,"--out",rust)
rust_events=read(rust/"events.json")
bad={"drain_target":"aero:missing:drain","use_radius_mm":850}
g_candidate=write(out/"resource-reimports.json",{str(unlock+1):{**profile,**bad}})
g_mod=write(out/"profile-valid-at-startup.json",{**profile,"street_cutoff_m":2.0,"broken_chair":True})
g_bad=write(out/"profile-invalid-at-startup.json",{**profile,**bad})
gp_mod=write(out/"stage-live.json",[
    {"before_tick":unlock+1,"expected_revision":1,"profile_patch":bad},
    {"before_tick":unlock+2,"expected_revision":2,"profile_patch":{"street_cutoff_m":3.0}},
    {"before_tick":neighborhood,"expected_revision":1,"profile_patch":{"street_cutoff_m":2.0,"broken_chair":True}},
])
gp_base=write(out/"stage-empty.json",[])
snap={}
for arm,edits in [
    ("G-base",[]),("G",["--content-profile",g_mod,"--content-reimports",g_candidate]),
    ("G+-base",["--author-edits",gp_base]),("G+",["--author-edits",gp_mod]),
]:
    path=out/arm
    opt=["--capture-godot"] if args.frames else []
    cmd(out,arm,sys.executable,baseline,"--out",path,"--input",tape,"--observe-content",",".join(scan),*opt,*edits)
    events=[json.loads(line) for line in (path/"events.ndjson").read_text().splitlines()]
    assert events==rust_events,(arm,next(((i,x,y) for i,(x,y) in enumerate(zip(events,rust_events)) if x!=y),"length"))
    snap[arm]={t:read(path/f"scene-{t:06}.json") for t in observe}
assert [e["kind"] for e in rust_events if e["tick"]==132]==["out-of-range"]
assert [(e["tick"],e["subject"]) for e in rust_events if e["kind"]=="enter"][0]==(137,"dream-lab")
assert [(e["tick"],e["subject"]) for e in rust_events if e["kind"]=="unlock"][0]==(113,"drain")

def faults(arm):
    return read(out/arm/"content-edits.json")
for arm in ["G","G+"]:
    head=faults(arm)[0]
    assert head["before_tick"]==114 and head["problem"]["code"]=="missing-reference" and head["problem"]["field"]=="drain_target",head
    assert head["problem"]["detail"]==bad["drain_target"],head
    assert not head["accepted"] and head["revision"]==1 and head["old"]==head["new"],head
    assert head["old_radius_mm"]==head["radius_mm"]==700 and head["drain_target"]=="drain",head
assert len(faults("G"))==1
assert len(faults("G+"))==3
assert faults("G+")[1]["problem"]["code"]=="stale-revision" and faults("G+")[1]["revision"]==1
assert faults("G+")[2]["accepted"] and faults("G+")[2]["revision"]==2 and faults("G+")[2]["old"]!=faults("G+")[2]["new"]
assert not faults("G-base") and not faults("G+-base")

# Launch real unmodified G resource loader with an invalid startup profile too.
# Its isolated project cannot produce gameplay results, not silently clamp or fall back.
bad_out=out/"G-invalid-start"
cmd(out,"G-invalid-start",sys.executable,baseline,"--out",bad_out,"--input",tape,"--content-profile",g_bad,expect=1)
bad_log=(bad_out/"stdout.log").read_text()
assert "missing-reference" in bad_log and "drain_target" in bad_log and not (bad_out/"result.json").exists()

def fields(view):
    return {k:view[k] for k in ("area","tick","position","facing","valves","memories","camera_eye","camera_forward","camera_fov","viewport")}
def near(u,v,eps=0.00001):return all(abs(a-b)<eps for a,b in zip(u,v,strict=True))
pairs={}
for arm in ["G","G+"]:
    ref,edit=snap[arm+"-base"],snap[arm]
    for t in observe:
        assert fields(ref[t])==fields(edit[t])==fields(snap["G-base"][t]),(arm,t)
    assert fields(edit[neighborhood])["position"]==[0,0,0]
    assert fields(edit[broken])["position"]==[0,0,0]
    assert fields(edit[broken+24])["position"]==[2400,0,0]
    for t in (neighborhood,broken,broken+24):
        assert near(edit[t]["camera_eye"],[2.4 if t==broken+24 else 0,1.55,0]) and near(edit[t]["camera_forward"],[0,-.07/math.sqrt(1+.07*.07),-1/math.sqrt(1+.07*.07)])
        assert edit[t]["viewport"]==[1920.0,1080.0] and edit[t]["camera_fov"]==68.0,edit[t]
    b,e=ref[neighborhood],edit[neighborhood]
    a=set(b["active_mesh_instance_ids"]);z=set(e["active_mesh_instance_ids"])
    assert a-z=={"street-hours"} and not z-a,(arm,a-z,z-a)
    sign=b["projection"]["street-hours"];off=e["projection"]["street-hours"]
    assert sign["frustum"]==off["frustum"]==35 and sign["witness"]==off["witness"]==35 and sign["visible"] and not off["visible"],(arm,sign,off)
    assert near(sign["position"],[.3,1.45,-3.6]) and near(sign["extent"],[.8,.38,.07])
    assert b["projection"]["street-hours-post"]==e["projection"]["street-hours-post"]
    if args.frames: assert b["captures"]!=[] and e["captures"]!=[]
    show=[]
    for tick in (broken,broken+24):
        b,e=ref[tick],edit[tick]
        a=set(b["active_mesh_instance_ids"]);z=set(e["active_mesh_instance_ids"])
        assert not a-z and z-a==chair_ids,(arm,a-z,z-a)
        assert b["projection"]["bs-review-pier"]["position"]==e["projection"]["bs-review-pier"]["position"]
        for obj in decor["secondary_chair"]:
            o=e["projection"][obj["id"]]
            assert o["visible"] and near(o["position"],obj["center"]) and near(o["extent"],obj["size"]),(arm,obj,o)
        witness=sum(e["projection"][id]["witness"] for id in chair_ids)
        if tick==broken:
            assert witness==0 and all(e["projection"][id]["blockers"].get("bs-review-pier")==35 for id in chair_ids),(arm,e)
        else: assert witness>0 and e["projection"]["bs-chair-back"]["witness"]>0,(arm,e)
        show.append(witness)
    pairs[arm]={"DE3":{"rejected_at":114,"recovery":137,"radius_mm":700},
        "NB4":{"removed":["street-hours"],"projected_inside":35,"base_visible":True,"edited_visible":False},
        "BS3":{"delta_ids":sorted(chair_ids),"hidden_then_revealed_aabb_samples":show}}

def frames():
    from PIL import Image
    lut=[(i/255)/12.92 if i/255<=.04045 else ((i/255+.055)/1.055)**2.4 for i in range(256)]
    def open_(arm,name):
        im=Image.open(out/arm/name).convert('RGB')
        assert im.size==(1920,1080),im.size
        return im
    def mae(a,b,roi):
        a=a.crop(roi).tobytes(); b=b.crop(roi).tobytes()
        return sum(abs(lut[x]-lut[y]) for x,y in zip(a,b,strict=True))/len(a)
    for arm in ("G","G+"):
        ref,edit=snap[arm+"-base"],snap[arm]
        for name,t,id in (("NB4",neighborhood,"street-hours"),("BS3-hidden",broken,"bs-chair-back"),("BS3-reveal",broken+24,"bs-chair-back")):
            a,b=ref[t],edit[t]
            x,y=map(round,b["projection"][id]["projected_px"])
            roi=(x-12,y-8,x+12,y+8)
            guard=(40,40,88,88)
            assert all(len(v["captures"])==31 and v["renderer"] for v in [a,b]),(arm,name)
            aa=open_(arm+"-base",a["captures"][0]); bb=open_(arm,b["captures"][0])
            noise=max(mae(img,open_(label,shot),r)
                for label,view,img in [(arm+"-base",a,aa),(arm,b,bb)] for shot in view["captures"][1:] for r in [roi,guard])
            limit=max(3/255,noise+1/255)
            change=mae(aa,bb,roi);control=mae(aa,bb,guard)
            assert control<=limit and ((change<=limit and aa.tobytes()==bb.tobytes()) if name.endswith('hidden') else change>limit),(arm,name,noise,limit,change,control)
            pairs[arm][name+"-pixel"]={"fixed_30_max_linear_mae":noise,"cutoff":limit,"roi_linear_mae":change,
                "guard_linear_mae":control,"renderer":a["renderer"],"roi":roi}
if args.frames:frames()
summary={"ordinary_tape_sha256":tape_sha,"matched_entire_ordered_events":len(rust_events),
    "sessions":5,"arms":pairs,"native_godot_pixels":args.frames,
    "qualifiers":["supplied inputs, not model discovery", "AABB probe isn't pixel or material parity",
        "ordinary G setups took prior copy; scripted reimport checks actual invalid live reference, not an editor feature",
        "independent operator timing, physical target, human perception and full visual equivalence not established"]}
write(out/"summary.json",summary)
print(json.dumps(summary,indent=2))
