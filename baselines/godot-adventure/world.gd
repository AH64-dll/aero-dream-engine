extends Node3D
# Independent GDScript implementation of the six authored rooms. All actions flow through
# the same InputEventKey dispatch for keyboard and replay. No diagnostic/control RPCs.
const AR=["deep-end","dream-lab","neighborhood","lullaby","arcade","broken-sky"]
const TOYS=["bell","kite","top","doll","moon"]
const LIGHT=["green","blue","apricot"]
const DIR=[Vector2i(0,-1),Vector2i(1,0),Vector2i(0,1),Vector2i(-1,0)]
const KEYS={"forward":KEY_W,"back":KEY_S,"left":KEY_A,"right":KEY_D,"turn_left":KEY_Q,"turn_right":KEY_E,"interact":KEY_F,"tune":KEY_T,"swap":KEY_R,"attack":KEY_J,"jump":KEY_SPACE,"dash":KEY_SHIFT,"retry":KEY_Y,"interrupt":KEY_X,"slide":KEY_C,"glide":KEY_G,"dive":KEY_V}
var world_data:Array=[]
var meshes:Dictionary={}
var area:=0
var pos:=Vector2i.ZERO
var facing:=0
var y:=0
var vy:=0
var flipped:=false
var ever:=false
var desk_ready:=-1
var remade:=false
var valves:Dictionary={}
var memories:Dictionary={}
var tuner:=false
var ren:=false
var boss:=30
var health:=3
var verse:=1
var toy_bits:=0
var open_to:=-1
var gather_to:=-1
var swing:=-1
var hit:=false
var last_slam:=0
var progress:=0
var expiry:=-1
var stamp:=0
var tick:=0
var ordinal:=0
var track:Array=[]
var output:FileAccess
var final_path:=""
var controls:Dictionary={}
var pulses:Dictionary={}
var cam:=Camera3D.new()
var hud:=Label.new()
var scenery:=Node3D.new()
var focus:=true
var holdoff:=0
var dash_until:=0
var seated:=false
var use_radius:=700
var desk_wait:=50
var flip_delay:=0
var fade_delay:=0
var flip_due:=-1
var fade_due:=-1
var retry_delay:=0
var retry_due:=-1
var slam_warn:=70
var slam_impact:=90
var slam_active_warn:=70
var slam_active_impact:=90
var open_ticks:Array=[480,420,390]
var authored_scatter_ticks:=50
var authored_effect_seed:=5158
var scatter_born:=-1
var scatter_ticks:=0
var effect_seed:=0
var effect_counter:=0
var scatter_visual:=preload("res://lab_scatter.gd").new()
var versus_revision:=1
var proof_pose:FileAccess
var ordinary_snapshot:=""
var ordinary_resume:=""
var proof_until:=-1
const CHECKPOINT=preload("res://authority_checkpoint.gd")
const BOUNDS={"use_radius_mm":[100,1400],"desk_delay_ticks":[1,600],"flip_delay_ticks":[0,600],"exit_fade_ticks":[0,600],"retry_delay_ticks":[0,600],"slam_warn_tick":[1,1799],"slam_impact_tick":[2,1800],"scatter_ticks":[1,600],"effect_seed":[0,4294967295]}
func _reset_slam():
    last_slam=tick
    slam_active_warn=slam_warn
    slam_active_impact=slam_impact
func _rules_snapshot()->Dictionary:
    return {"use_radius_mm":use_radius,"desk_delay_ticks":desk_wait,"flip_delay_ticks":flip_delay,"exit_fade_ticks":fade_delay,"retry_delay_ticks":retry_delay,"slam_warn_tick":slam_warn,"slam_impact_tick":slam_impact,"open_ticks":open_ticks.duplicate(),"scatter_ticks":authored_scatter_ticks,"effect_seed":authored_effect_seed}
func _apply_rule_group(data:Dictionary)->bool:
    if data.is_empty() or data.size()>16:return false
    var pending=_rules_snapshot()
    for k in data:
        if not k is String or not pending.has(k):return false
        var v=data[k]
        if k=="open_ticks":
            if not v is Array or v.size()!=3:return false
            var times=[]
            for t in v:
                if not _integer(t) or int(t)<2 or int(t)>1800:return false
                times.append(int(t))
            pending[k]=times
        else:
            if not _integer(v) or not BOUNDS.has(k) or int(v)<int(BOUNDS[k][0]) or int(v)>int(BOUNDS[k][1]):return false
            pending[k]=int(v)
    if pending.slam_warn_tick>=pending.slam_impact_tick:return false
    use_radius=pending.use_radius_mm;desk_wait=pending.desk_delay_ticks;flip_delay=pending.flip_delay_ticks;fade_delay=pending.exit_fade_ticks
    retry_delay=pending.retry_delay_ticks;slam_warn=pending.slam_warn_tick;slam_impact=pending.slam_impact_tick;open_ticks=pending.open_ticks
    authored_scatter_ticks=pending.scatter_ticks;authored_effect_seed=pending.effect_seed
    return true
func _integer(n)->bool:
    return (typeof(n)==TYPE_INT or typeof(n)==TYPE_FLOAT) and is_finite(float(n)) and absf(float(n))<=4294967295.0 and float(n)==floorf(float(n))
func _set_rule(k:String,raw)->bool:
    return _apply_rule_group({k:raw})

var content := preload("res://content_controls.gd").new()
var sub:=false
func _ready():
    # Shared geometry is copied by the launcher, never fetched from a private preexisting game.
    var csv=FileAccess.open("res://rooms.csv",FileAccess.READ)
    if not csv:push_error("missing authored rooms.csv; use godot_adventure.py");get_tree().quit(3);return
    csv.get_csv_line()
    while not csv.eof_reached():
        var r=csv.get_csv_line()
        if r.size()==9:world_data.append({"room":r[0],"id":r[1],"kind":r[2],"center":Vector3i(int(r[3]),int(r[4]),int(r[5])),"half":Vector3i(int(r[6]),int(r[7]),int(r[8]))})
    var content_error: Dictionary = content.load_base(world_data)
    if not content_error.is_empty():
        push_error(JSON.stringify(content_error));get_tree().quit(4);return
    use_radius = int(content.profile.use_radius_mm)
    if FileAccess.file_exists("res://isolated-content-reimports.json"):
        var candidates = JSON.parse_string(FileAccess.get_file_as_string("res://isolated-content-reimports.json"))
        if not candidates is Dictionary or not content.register_reimports(candidates):
            push_error("invalid content reimport targets");get_tree().quit(4);return
    if FileAccess.file_exists("res://authored-rules.json"):
        var authored=JSON.parse_string(FileAccess.get_file_as_string("res://authored-rules.json"))
        if not authored is Dictionary:push_error("bad authored settings");get_tree().quit(4);return
        if not authored.is_empty() and not _apply_rule_group(authored):push_error("bad authored setting");get_tree().quit(4);return
    for a in OS.get_cmdline_user_args():
        if a.begins_with("--content-output="):content.out=a.trim_prefix("--content-output=")
        if a.begins_with("--content-observe=") and not content.observe(a.trim_prefix("--content-observe=")):
            push_error("invalid observational tick list");get_tree().quit(4);return
        if a=="--content-capture":content.capture=true
        if a.begins_with("--trace="):output=FileAccess.open(a.trim_prefix("--trace="),FileAccess.WRITE)
        if a.begins_with("--result="):final_path=a.trim_prefix("--result=")
        if a.begins_with("--proof-pose="):proof_pose=FileAccess.open(a.trim_prefix("--proof-pose="),FileAccess.WRITE)
        if a.begins_with("--proof-save="):ordinary_snapshot=a.trim_prefix("--proof-save=")
        if a.begins_with("--proof-resume="):ordinary_resume=a.trim_prefix("--proof-resume=")
        if a.begins_with("--proof-until="):
            var v=a.trim_prefix("--proof-until=")
            if not v.is_valid_int() or int(v)<1:push_error("invalid stop tick");get_tree().quit(4);return
            proof_until=int(v)
        if a.begins_with("--input="):
            var fh=FileAccess.open(a.trim_prefix("--input="),FileAccess.READ)
            if not fh:push_error("missing input");get_tree().quit(3);return
            if fh.get_length()>8388608 or fh.get_line()!="tick,side,forward,turn,action":push_error("bad trace header or size");get_tree().quit(3);return
            while not fh.eof_reached():
                var line=fh.get_line()
                if line.is_empty() and fh.eof_reached():break
                var row=line.split(",")
                if row.size()!=5 or not row[0].is_valid_int() or int(row[0])!=track.size()+1 or track.size()>=100000:push_error("invalid trace row/tick");get_tree().quit(3);return
                for i in range(1,4):
                    if not row[i].is_valid_int() or absi(int(row[i]))>1:push_error("invalid axis");get_tree().quit(3);return
                if row[4]!="-":
                    var distinct:Dictionary={}
                    for k in row[4].split("+"):
                        if not k in ["interact","attack","dash","jump","tune","swap","retry","interrupt","slide","glide","dive","unfocused"] or distinct.has(k):push_error("invalid trace pulse");get_tree().quit(3);return
                        distinct[k]=true
                track.append(row)
            if track.is_empty():push_error("empty trace");get_tree().quit(3);return
    if not content.requested.is_empty():
        get_window().content_scale_size=Vector2i(1920,1080)
        get_window().content_scale_mode=Window.CONTENT_SCALE_MODE_VIEWPORT
    var env:=WorldEnvironment.new()
    env.environment=Environment.new()
    env.environment.background_mode=Environment.BG_COLOR;env.environment.background_color=Color(.19,.37,.48)
    env.environment.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR;env.environment.ambient_light_color=Color(.8,.9,1)
    env.environment.fog_enabled=true;env.environment.fog_density=.045;add_child(env)
    var sun:=DirectionalLight3D.new();sun.rotation_degrees=Vector3(-54,-24,0);add_child(sun)
    add_child(scenery);add_child(scatter_visual);cam.fov=68;add_child(cam);cam.current=true
    hud.position=Vector2(14,12);hud.add_theme_font_size_override("font_size",19);add_child(hud)
    # Content re-import has a distinct author transaction and is not in this ordinary snapshot.
    if (ordinary_resume!="" or ordinary_snapshot!="") and FileAccess.file_exists("res://isolated-content-reimports.json"):
        push_error("checkpoint cannot cross an untracked content reimport");get_tree().quit(4);return
    if ordinary_resume!="" and not CHECKPOINT.restore(self,ordinary_resume):push_error("incompatible comparator checkpoint");get_tree().quit(4);return
    if (proof_until>=0 or ordinary_resume!="" or ordinary_snapshot!="") and (track.is_empty() or tick>=track.size() or (proof_until>=0 and (proof_until<=tick or proof_until>track.size()))):
        push_error("invalid bounded comparator replay");get_tree().quit(4);return
    _build()
    if ordinary_resume!="":
        if meshes.has("desk"):meshes["desk"].visible=desk_ready<0
        for id in memories:
            if meshes.has(id):meshes[id].visible=false
        for n in range(TOYS.size()):
            if meshes.has(TOYS[n]):meshes[TOYS[n]].visible=not bool(toy_bits&(1<<n))
func _build():
    for n in scenery.get_children():scenery.remove_child(n);n.queue_free()
    meshes.clear()
    _mesh(Vector3(0,-.11,-2.7),Vector3(8,.20,7),Color(.19,.46,.51),false)
    for o in world_data:
        if o.room==AR[area]:
            var c:Color={"enemy":Color(.57,.22,.43),"portal":Color(.36,.77,.78),"valve":Color(.87,.35,.16),"toy":Color(.93,.67,.21),"memory":Color(.94,.72,.35),"beacon":Color(.41,.83,.62)}.get(o.kind,Color(.56,.68,.78))
            meshes[o.id]=_mesh(Vector3(o.center)*.001,Vector3(o.half)*.002,c,o.kind in ["toy","memory","enemy","beacon","valve"])
    _build_content()
func _build_content():
    content.build(self)
func _mesh(p:Vector3,size:Vector3,c:Color,ball:bool)->MeshInstance3D:
    var n=MeshInstance3D.new()
    if ball:
        n.mesh=SphereMesh.new();n.scale=size
    else:
        var box=BoxMesh.new();box.size=size;n.mesh=box
    var mat:=StandardMaterial3D.new();mat.albedo_color=c;mat.roughness=.38
    n.material_override=mat;n.position=p;scenery.add_child(n);return n
func _input(event):
    if event is InputEventKey and not event.echo and focus:
        for k in KEYS:
            if event.physical_keycode==KEYS[k]:
                controls[k]=event.pressed
                if event.pressed:pulses[k]=true
func _notification(n):
    if n==NOTIFICATION_APPLICATION_FOCUS_OUT:focus=false;controls.clear();pulses.clear()
    elif n==NOTIFICATION_APPLICATION_FOCUS_IN:focus=true
func _key(k:String,down:bool):
    var e:=InputEventKey.new();e.physical_keycode=KEYS[k];e.pressed=down
    Input.parse_input_event(e);Input.flush_buffered_events()
func _log_event(k:String,id:String,v:int):
    if output:output.store_line(JSON.stringify({"tick":tick,"ordinal":ordinal,"kind":k,"subject":id,"value":v}))
    ordinal+=1
func _enter(a:int):
    area=a;pos=Vector2i.ZERO;y=0;vy=0;facing=0;flipped=false;flip_due=-1;fade_due=-1;dash_until=0;seated=false;scatter_born=-1;desk_ready=-1;swing=-1;hit=false;retry_due=-1;_reset_slam()
    _build();_log_event("enter",AR[area],0)
func _nearest(kinds:Array,r:int,aim:=false):
    var candidate=null;var best=2147483647;var d:Vector2i=DIR[facing]
    for o in world_data:
        if o.room!=AR[area] or not o.kind in kinds:continue
        var dx=o.center.x-pos.x;var dz=o.center.z-pos.y;var ds=dx*dx+dz*dz
        if ds>r*r or aim and (dx*d.x+dz*d.y<=0 or absi(dx*d.y-dz*d.x)>350):continue
        if ds<best or ds==best and o.id<candidate.id:best=ds;candidate=o
    return candidate
func _foot(o,p:Vector2i)->bool:
    return absi(p.x-o.center.x)<=o.half.x+150 and absi(p.y-o.center.z)<=o.half.z+150
func _blocked(p:Vector2i)->bool:
    if absi(p.x)>3800 or p.y < -6000 or p.y>500:return true
    for o in world_data:
        if o.room==AR[area] and (o.kind=="scenery" or (o.kind=="desk" and desk_ready<0)) and _foot(o,p) and y<o.center.y+o.half.y+100:return true
    return false
func _move(d:Vector2i):
    for delta in [Vector2i(d.x,0),Vector2i(0,d.y)]:
        if delta!=Vector2i.ZERO and not _blocked(pos+delta):pos+=delta
func _physics_process(_dt):
    tick+=1;ordinal=0
    content.before_step(self)
    if not track.is_empty():
        var row=track[tick-1]
        var wanted={"left":int(row[1])<0,"right":int(row[1])>0,"forward":int(row[2])>0,"back":int(row[2])<0}
        for k in wanted:if bool(controls.get(k,false))!=wanted[k]:_key(k,wanted[k])
        if int(row[3])!=0:
            var rot="turn_left" if int(row[3])<0 else "turn_right"
            _key(rot,true);_key(rot,false)
        if row[4]!="-":
            var acts=row[4].split("+")
            if "unfocused" in acts:
                controls.clear();pulses.clear()
            else:
                for k in acts:_key(k,true);_key(k,false)
    _step()
    cam.position=Vector3(pos.x*.001,(y+(-1550 if flipped else (1150 if seated else 1550)))*.001,pos.y*.001)
    cam.rotation=Vector3(-atan(.07),-facing*PI*.5,PI if flipped else 0.0)
    var scatter_age=tick-scatter_born if scatter_born>=0 and tick-scatter_born<scatter_ticks else -1
    scatter_visual.render_phase(scatter_age,scatter_ticks,effect_seed)
    content.visibility(self)
    hud.text="%s   %s   %d/3 pumps   %d/6 memories   Heart %d   Stamp %d\nWASD move · Q/E turn · F use · T tune · R swap · J strike"%[AR[area].to_upper(),"Ren" if ren else "Scientist",valves.size(),memories.size(),boss,stamp]
    if proof_pose:
        proof_pose.store_line(JSON.stringify({"tick":tick,"area":AR[area],"x_mm":pos.x,"y_mm":y,"z_mm":pos.y,"facing":facing,"grounded":not _pool() and y==(3200 if flipped else 0),"desk_solid":area==1 and desk_ready<0,"upside_down":flipped,"hp":health,"boss_hp":boss,"toy_mask":toy_bits,"open":open_to>=0,"stamps":stamp,"seated":seated,"drain_completed":area>0,"scatter_age_ticks":scatter_age if scatter_age>=0 else null,"scatter_duration_ticks":scatter_ticks,"scatter_seed":effect_seed}))
    content.observe_frame(self)
    pulses.clear()
    if not track.is_empty() and tick>=(proof_until if proof_until>=0 else track.size()):
        content.finish()
        if proof_pose:proof_pose.flush()
        if ordinary_snapshot!="" and not CHECKPOINT.save(self,ordinary_snapshot):push_error("checkpoint exists or not writable");get_tree().quit(4);return
        if output:output.flush()
        if final_path!="":
            var f=FileAccess.open(final_path,FileAccess.WRITE);f.store_string(JSON.stringify({"area":AR[area],"tick":tick,"boss_hp":boss,"hp":health,"valves":valves.size(),"memories":memories.size(),"actor":"ren" if ren else "scientist","mask":toy_bits,"stamps":stamp,"x_mm":pos.x,"z_mm":pos.y}));f.close()
        get_tree().quit()
func _pool()->bool:
    return area==0 and pos.x>=2600 and pos.x<=3800 and pos.y>=-5500 and pos.y<=-1100
func _show_toys():
    for id in TOYS:
        if meshes.has(id):meshes[id].visible=true
func _flip():
    flipped=not flipped;ever=true;vy=0;_log_event("gravity","lab",-1 if flipped else 1)
func _step():
    if fade_due>=0:
        if tick>=fade_due:_enter(1)
        return
    if flip_due>=0 and tick>=flip_due:
        flip_due=-1;_flip();pulses.erase("interact")
    if seated:
        if pulses.has("interact"):seated=false;_log_event("stand","reading-seat",0)
        return
    if health==0:
        if pulses.has("retry") and retry_due<0:retry_due=tick+retry_delay
        if retry_due>=0 and tick>=retry_due:
            health=3;boss=30;verse=1;toy_bits=0;gather_to=-1;open_to=-1;ren=false;_enter(3);_log_event("retry","lullaby-heart",3)
        return
    if gather_to>=0 and tick>=gather_to:toy_bits=0;gather_to=-1;_show_toys();_log_event("regather","toys",0)
    if open_to>=0 and tick>=open_to:toy_bits=0;open_to=-1;_reset_slam();_show_toys();_log_event("closed","lullaby-heart",0)
    if expiry>=0 and tick>=expiry:progress=0;expiry=-1;_log_event("timeout","arcade",0)
    facing=posmod(facing+int(pulses.has("turn_right"))-int(pulses.has("turn_left")),4)
    var dir:Vector2i=DIR[facing]
    var fw=int(controls.get("forward",false))-int(controls.get("back",false));var side=int(controls.get("right",false))-int(controls.get("left",false))
    var floor_y=3200 if flipped else 0
    var was_pool=_pool()
    var was_under=was_pool and y+1550 < -220
    if was_pool:
        vy=0
        var goal=-2200 if pulses.has("dive") else (0 if pulses.has("jump") else -550)
        y+=clampi(goal-y,-110,110)
    else:
        if pulses.has("jump") and y==floor_y:
            vy=-195 if flipped else 195;_log_event("jump","player",0)
        vy=clampi(vy+(18 if flipped else -18),-216,216)
        if pulses.has("glide") and not flipped and y>0 and vy < -55:vy=-55
        var n=y+vy;y=clampi(n,0,3200)
        if n!=y or y==floor_y:vy=0
    _move((dir*fw+Vector2i(-dir.y,dir.x)*side)*(71 if fw and side else 100))
    if pulses.has("slide") and not was_pool and y==floor_y and tick>=dash_until:
        dash_until=tick+10
        for i in range(2):_move(dir*100)
        _log_event("slide","player",0)
    if pulses.has("dash") and tick>=dash_until:
        dash_until=tick+18
        for i in range(3):_move(dir*100)
        _log_event("dash","player",0)
    if was_pool!=_pool():
        _log_event("enter-water" if _pool() else "leave-water","deep-end.pool",0)
        if not _pool() and y<0:y=0;vy=0
    var under=_pool() and y+1550 < -220
    if under!=was_under:_log_event("submerge" if under else "surface","deep-end.pool",y+1550)
    if area==1 and desk_ready>=0 and tick>=desk_ready:
        var desk=_nearest(["desk"],10000)
        if not _foot(desk,pos):desk_ready=-1;remade=true;meshes.desk.visible=true;_log_event("solid","desk",1)
    if pulses.has("swap") and tuner and area==3:ren=not ren;swing=-1;_log_event("swap","ren" if ren else "scientist",0)
    if pulses.has("tune") and area==3 and not ren and tuner and boss>0 and open_to<0:
        var toy=_nearest(["toy"],1400,true)
        if toy:
            var bit=1<<TOYS.find(toy.id)
            if not toy_bits&bit:
                toy_bits|=bit;if_start_gather();meshes[toy.id].visible=false;_log_event("unmade",toy.id,toy_bits)
                if toy_bits==31:open_to=tick+open_ticks[verse-1];gather_to=-1;_log_event("open","lullaby-heart",open_to-tick)
    if pulses.has("interrupt"):swing=-1;hit=false
    if area==3 and ren and pulses.has("attack") and not pulses.has("interrupt") and swing<0:swing=tick;hit=false;_log_event("swing","ren",0)
    if swing>=0:
        var t=tick-swing
        if t>=5 and t<8 and not hit and _nearest(["enemy"],1100,true):
            hit=true
            if open_to>=0 and boss>0:
                var old=boss;boss=maxi(0,boss-4);_log_event("hit","lullaby-heart",boss)
                if boss==0:open_to=-1;_log_event("defeated","lullaby-heart",0)
                elif old>20 and boss<=20 or old>10 and boss<=10:
                    verse+=1;_reset_slam();open_to=-1;toy_bits=0;gather_to=-1
                    for name in TOYS:meshes[name].visible=true
                    _log_event("verse","lullaby-heart",verse)
            else:_log_event("guard","lullaby-heart",0)
        if t>=18:swing=-1
    if area==3 and boss>0 and open_to<0:
        if tick-last_slam==slam_active_warn:_log_event("warn","slam",slam_active_impact-slam_active_warn)
        if tick-last_slam>=slam_active_impact:
            _reset_slam()
            if _nearest(["enemy"],1350) and y<450:
                health-=1;_log_event("hurt","slam",health)
                if health==0:_log_event("down","player",0);return
    if pulses.has("interact"):_use()
func if_start_gather():
    if gather_to<0:gather_to=tick+300
func _use():
    var o=_nearest(["valve","desk","switch","memory","tuner","portal","beacon","seat"],use_radius)
    if not o:_log_event("out-of-range","use",0);return
    if o.kind=="valve":
        if not valves.has(o.id):
            valves[o.id]=1;_log_event("valve",o.id,valves.size())
            if valves.size()==3:_log_event("unlock","drain",3)
    elif area==1 and o.kind=="desk" and desk_ready<0:
        desk_ready=tick+desk_wait;meshes.desk.visible=false
        scatter_born=tick;effect_counter=(effect_counter+1)&0xffffffff;scatter_ticks=authored_scatter_ticks
        effect_seed=(authored_effect_seed+effect_counter*1664525)&0xffffffff
        _log_event("scatter","desk",desk_wait)
    elif area==1 and o.kind=="switch" and flip_due<0:
        if flip_delay==0:_flip()
        else:flip_due=tick+flip_delay;_log_event("gather","gravity-console",flip_delay)
    elif o.kind=="memory":
        if not memories.has(o.id):
            memories[o.id]=1;meshes[o.id].visible=false;_log_event("memory",o.id,memories.size())
            if memories.size()==6:_log_event("audio","tv-hum",1)
    elif area==2 and o.kind=="seat":seated=true;_log_event("seat","reading-seat",1)
    elif area==2 and o.kind=="tuner" and memories.size()==6 and not tuner:tuner=true;_log_event("equip","tuner",1)
    elif area==4 and o.kind=="beacon" and progress<3 and o.id==LIGHT[progress]:
        progress+=1;if_start_arcade();_log_event("beacon",o.id,progress)
    elif area==5 and o.kind=="beacon":_log_event("lookout","horizon",stamp)
    elif o.kind=="portal" and ((area==0 and valves.size()==3 and o.id==content.profile.drain_target) or (area==1 and ever and remade) or (area==2 and tuner) or (area==3 and boss==0) or (area==4 and progress==3)):
        if area==4 and not stamp:stamp=1;_log_event("stamp","arcade",1)
        if area==0 and fade_delay>0:fade_due=tick+fade_delay;_log_event("fade","drain",fade_delay)
        else:_enter(area+1)
    else:_log_event("unavailable",o.id,0)
func if_start_arcade():
    if progress==1:expiry=tick+240
    if progress==3:expiry=-1
