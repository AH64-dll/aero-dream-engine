extends RefCounted
# Explicit comparator checkpoint. Never read from normal InputEventKey or ordinary CSV.
# Fingerprint detects accidental edits and mismatched project, not malicious local authors.
const FORMAT = "aero-godot-authority-v1"
const RANGE={"tick":[0,100000],"area":[0,5],"y":[-2200,3200],"vy":[-216,216],"facing":[0,3],"desk_ready":[-1,100600],"boss":[0,30],"health":[0,3],"verse":[1,3],"toy_bits":[0,31],"open_to":[-1,101800],"gather_to":[-1,101800],"swing":[-1,100000],"last_slam":[0,100000],"progress":[0,3],"expiry":[-1,100240],"stamp":[0,1],"dash_until":[0,100018],"flip_due":[-1,100600],"fade_due":[-1,100600],"retry_due":[-1,100600],"slam_active_warn":[1,1799],"slam_active_impact":[2,1800],"versus_revision":[1,101],"scatter_born":[-1,100000],"scatter_ticks":[0,600],"effect_seed":[0,4294967295],"effect_counter":[0,4294967295]}
const FLAGS=["flipped","ever","remade","tuner","ren","hit","seated"]
static func _integer(v)->bool:
    return ((typeof(v)==TYPE_INT or typeof(v)==TYPE_FLOAT) and is_finite(float(v)) and absf(float(v))<=4294967295.0 and floorf(float(v))==float(v))
static func _authority()->String:
    var ids=[]
    for name in ["project.godot","world.tscn","world.gd","authority_checkpoint.gd","lab_scatter.gd","campaign_plus.gd","content_controls.gd","rooms.csv","authored-rules.json","scene-profile.json","held-decor.json","isolated-author-operations.json"]:
        var p="res://"+name
        ids.append(name+"="+(FileAccess.get_sha256(p) if FileAccess.file_exists(p) else "absent"))
    return "\n".join(ids).sha256_text()
static func record(w)->Dictionary:
    var state={}
    for k in RANGE:state[k]=w.get(k)
    for k in FLAGS:state[k]=w.get(k)
    state["position"]=[w.pos.x,w.pos.y]
    state["valves"]=w.valves.duplicate();state["memories"]=w.memories.duplicate()
    state["rules"]=w._rules_snapshot()
    return state
static func save(w,path:String)->bool:
    if FileAccess.file_exists(path):return false
    var payload=JSON.stringify(record(w))
    var f=FileAccess.open(path,FileAccess.WRITE)
    if not f:return false
    f.store_string(JSON.stringify({"format":FORMAT,"authority":_authority(),"sha256":payload.sha256_text(),"payload":payload}))
    return f.get_error()==OK
static func _ids(w,given,kind:String)->bool:
    if not given is Dictionary or given.size()>(3 if kind=="valve" else 6):return false
    for k in given:
        if given[k]!=1 or not w.world_data.any(func(o):return o.kind==kind and o.id==k):return false
    return true
static func restore(w,path:String)->bool:
    var f=FileAccess.open(path,FileAccess.READ)
    if not f or f.get_length()>8192:return false
    var e=JSON.parse_string(f.get_as_text())
    if not e is Dictionary or e.get("format")!=FORMAT or e.get("authority")!=_authority() or not e.get("payload") is String or e["payload"].sha256_text()!=e.get("sha256"):return false
    var state=JSON.parse_string(e["payload"])
    if not state is Dictionary or state.size()!=RANGE.size()+FLAGS.size()+4:return false
    for k in RANGE:
        var v=state.get(k)
        if not _integer(v) or int(v)<RANGE[k][0] or int(v)>RANGE[k][1]:return false
    for k in FLAGS:
        if not state.get(k) is bool:return false
    var pos=state.get("position")
    if not pos is Array or pos.size()!=2 or not _integer(pos[0]) or not _integer(pos[1]) or abs(int(pos[0]))>3800 or int(pos[1]) < -6000 or int(pos[1])>500:return false
    var area=int(state["area"]);var n=int(state["tick"])
    if not _ids(w,state.get("valves"),"valve") or not _ids(w,state.get("memories"),"memory"):return false
    if area>0 and state["valves"].size()!=3:return false
    if area>1 and not (state["remade"] and state["ever"]):return false
    if (area>2 or state["tuner"]) and state["memories"].size()!=6:return false
    if area>3 and state["boss"]!=0 or area==5 and state["stamp"]!=1:return false
    if state["seated"] and area!=2 or state["health"]==0 and area!=3:return false
    if state["open_to"]!=-1 and (area!=3 or state["open_to"]<=n or state["toy_bits"]!=31 or state["boss"]==0):return false
    if state["retry_due"]!=-1 and (state["health"]!=0 or state["retry_due"]<=n):return false
    if state["fade_due"]!=-1 and (area!=0 or state["fade_due"]<=n or state["valves"].size()!=3):return false
    if state["flip_due"]!=-1 and (area!=1 or state["flip_due"]<=n):return false
    if state["scatter_born"]!=-1 and (area!=1 or state["scatter_born"]>n or state["scatter_ticks"]<=0):return false
    if state["last_slam"]>n or state["swing"]>n or state["slam_active_warn"]>=state["slam_active_impact"]:return false
    if not state.get("rules") is Dictionary or state["rules"].size()!=w._rules_snapshot().size() or not w._apply_rule_group(state["rules"]):return false
    for k in RANGE:w.set(k,int(state[k]))
    for k in FLAGS:w.set(k,state[k])
    w.pos=Vector2i(int(pos[0]),int(pos[1]));w.valves=state["valves"];w.memories=state["memories"]
    return true
