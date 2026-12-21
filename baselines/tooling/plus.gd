extends "res://lobby.gd"
# Optional G+ transport only. Loaded in a fresh case copy by runner; not included in G.
# Mode is fixed by launcher; sequential normal-input trace only, no hidden state in acknowledgments.
var bridge:=""
var role:="player"
var request_id:=0
var generation:=1
var hold_plus:Dictionary={}
var staged:Dictionary={}
var stage_base:=0
var remaining:=0
var pending_id:=0
var next_pulse:=""
func _ready():
    super()
    for a in OS.get_cmdline_user_args():
        if a.begins_with("--bridge="): bridge=a.trim_prefix("--bridge=")
        if a=="--author":role="author"
    if bridge.is_empty():push_error("missing bridge");get_tree().quit(2);return
    _send(0,{"status":"ready","role":role})
func _send(i:int,payload:Dictionary):
    var p=bridge+"/reply-"+str(i)
    var f=FileAccess.open(p+".part",FileAccess.WRITE)
    f.store_string(JSON.stringify(payload)); f.close()
    DirAccess.rename_absolute(p+".part",p)
func _physics_process(dt:float):
    if remaining>0:
        if next_pulse!="":
            records[tick+1]=records.get(tick+1,[])+[[next_pulse,true]]
            records[tick+2]=records.get(tick+2,[])+[[next_pulse,false]]
            next_pulse=""
        super(dt);remaining-=1
        if remaining==0:_send(pending_id,{"status":"ok","tick":tick,"proof":"intent-only"})
        return
    var path=bridge+"/request-"+str(request_id+1)
    if not FileAccess.file_exists(path):return
    var f=FileAccess.open(path,FileAccess.READ)
    if f.get_length()>2048:
        request_id+=1;_send(request_id,{"status":"error","code":"bounded-message"});return
    var req=JSON.parse_string(f.get_as_text())
    request_id+=1
    if typeof(req)!=TYPE_DICTIONARY or req.get("id")!=request_id:
        _send(request_id,{"status":"error","code":"bad-id"});return
    var op=req.get("op","")
    if op=="quit":_send(request_id,{"status":"ok"});get_tree().quit();return
    if op=="hold":
        var name=req.get("key","")
        if not name in ["left","right","forward","back"] or typeof(req.get("down"))!=TYPE_BOOL:
            _send(request_id,{"status":"error","code":"invalid-control"});return
        records[tick+1]=records.get(tick+1,[])+[[name,req.down]]
        _send(request_id,{"status":"ok","proof":"intent-only"});return
    if op=="step":
        var n=req.get("ticks",0);var pulse=req.get("pulse","")
        if typeof(n)!=TYPE_FLOAT or int(n)!=n or n<1 or n>60 or not pulse in ["","interact","attack","turn_left","turn_right"]:
            _send(request_id,{"status":"error","code":"step-budget"});return
        remaining=int(n);pending_id=request_id;next_pulse=pulse;return
    if op=="capture":
        if DisplayServer.get_name()=="headless":_send(request_id,{"status":"error","code":"no-render"});return
        await RenderingServer.frame_post_draw
        var fname="frame-"+str(request_id)+".png"
        var rc=get_viewport().get_texture().get_image().save_png(bridge+"/"+fname)
        _send(request_id,{"status":"ok" if rc==OK else "error","tick":tick,"file":fname,"generation":generation,"camera":"player","proof":"frame-readback" if rc==OK else "not-assessed"});return
    if role!="author": _send(request_id,{"status":"error","code":"forbidden"});return
    if op=="stage":
        var g=req.get("base",0);var fog=req.get("fog_milli",-1);var start=req.get("strike_begin",-1)
        if g!=generation:_send(request_id,{"status":"error","code":"stale-base","retained":generation});return
        if typeof(fog)!=TYPE_FLOAT or typeof(start)!=TYPE_FLOAT or fog!=int(fog) or start!=int(start) or fog<0 or fog>1000 or start<0 or start>=8:
            _send(request_id,{"status":"error","code":"invalid-field","retained":generation});return
        staged={"fog_milli":int(fog),"strike_begin":int(start)};stage_base=generation
        _send(request_id,{"status":"ok","state":"staged","base":generation});return
    if op=="apply":
        if staged.is_empty() or req.get("base",0)!=generation or stage_base!=generation:_send(request_id,{"status":"error","code":"stale-base"});return
        fog_milli=staged.fog_milli;strike_begin=staged.strike_begin
        for n in get_children():
            if n is WorldEnvironment: n.environment.fog_density=fog_milli*.001
        staged.clear();generation+=1
        _send(request_id,{"status":"ok","generation":generation,"effective_before_tick":tick+1,"evidence":"pending"});return
    _send(request_id,{"status":"error","code":"unknown-op"})
