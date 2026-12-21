extends Node3D
const KEYS={"forward":KEY_W,"back":KEY_S,"left":KEY_A,"right":KEY_D,"turn_left":KEY_Q,"turn_right":KEY_E,"interact":KEY_F,"attack":KEY_SPACE}
const DIRS=[Vector2i(0,-1),Vector2i(1,0),Vector2i(0,1),Vector2i(-1,0)]
@export_range(0,1000) var fog_milli:int=40
@export_range(0,7) var strike_begin:int=5
var pinned_strike:int=5
var tick:=0
var p:=Vector2i.ZERO
var facing:=0
var hp:=30
var valve:=false
var clock:=-1
var hit:=false
var freeze:=0
var cooldown:=0
var focus:=true
var camera:=Camera3D.new()
var hud:=Label.new()
var valve_mesh:MeshInstance3D
var records:Dictionary={}
var held:Dictionary={}
var trace:FileAccess
var capture_tick:=-1
var capture_path:=""
var stop_tick:=-1
func _ready():
    for key in KEYS:
        InputMap.add_action(key)
        var ev:=InputEventKey.new()
        ev.physical_keycode=KEYS[key]
        InputMap.action_add_event(key,ev)
    for a in OS.get_cmdline_user_args():
        if a.begins_with("--input="): _load(a.trim_prefix("--input="))
        if a.begins_with("--trace="): trace=FileAccess.open(a.trim_prefix("--trace="),FileAccess.WRITE)
        if a.begins_with("--stop="): stop_tick=int(a.trim_prefix("--stop="))
        if a.begins_with("--capture-tick="): capture_tick=int(a.trim_prefix("--capture-tick="))
        if a.begins_with("--capture="): capture_path=a.trim_prefix("--capture=")
    camera.fov=68
    add_child(camera)
    camera.current=true
    var env:=WorldEnvironment.new()
    env.environment=Environment.new()
    env.environment.background_mode=Environment.BG_COLOR
    env.environment.background_color=Color(.29,.52,.65)
    env.environment.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
    env.environment.ambient_light_color=Color(.87,.93,1)
    env.environment.ambient_light_energy=.60
    env.environment.fog_enabled=true
    env.environment.fog_density=fog_milli*.001
    add_child(env)
    var sun:=DirectionalLight3D.new()
    sun.rotation_degrees=Vector3(-50,-25,0)
    sun.shadow_enabled=true
    add_child(sun)
    _box(Vector3(0,-.15,-2.2),Vector3(9,.2,6),Color(.16,.44,.48))
    _box(Vector3(2,-.1,-2.5),Vector3(1.8,.2,4.8),Color(.12,.67,.44))
    _box(Vector3(0,1,-1.5),Vector3(1.30,2,.50),Color(.48,.57,.61))
    _box(Vector3(0,1,-5),Vector3(1.5,2,.3),Color(.06,.38,.54))
    valve_mesh=_box(Vector3(2,1,-3),Vector3(.5,.5,.3),Color(.85,.25,.12))
    _box(Vector3(2,1,-3.9),Vector3(.7,2,.7),Color(.85,.25,.12))
    hud.position=Vector2(18,18)
    hud.add_theme_font_size_override("font_size",20)
    add_child(hud)
    _view()
func _box(pos:Vector3,size:Vector3,col:Color)->MeshInstance3D:
    var node:=MeshInstance3D.new()
    var mesh:=BoxMesh.new()
    mesh.size=size
    var mat:=StandardMaterial3D.new()
    mat.albedo_color=col
    mesh.material=mat
    node.mesh=mesh
    node.position=pos
    add_child(node)
    return node
func _view():
    camera.position=Vector3(p.x*.001,1.60,p.y*.001)
    camera.rotation.y=-PI*.5*facing
    valve_mesh.rotation.z=PI*.25 if valve else 0.0
    hud.text="Flooded lobby   |   %s   |   Target %d/30\nWASD move   Q/E turn   F valve   Space attack"%["Valve turned" if valve else "Find the valve",hp]
func _load(path:String):
    for line in FileAccess.get_file_as_string(path).split("\n"):
        if line.is_empty() or line.begins_with("#"): continue
        var cols=line.split("\t")
        if cols.size()!=3 or not cols[0].is_valid_int() or not KEYS.has(cols[1]) or not cols[2] in ["down","up"]:
            push_error("invalid normal-input trace");get_tree().quit(3);return
        var at=int(cols[0])
        if not records.has(at): records[at]=[]
        records[at].append([cols[1],cols[2]=="down"])
func _notification(what:int):
    if what==NOTIFICATION_APPLICATION_FOCUS_OUT:
        focus=false
        for k in KEYS: Input.action_release(k)
        held.clear()
    elif what==NOTIFICATION_APPLICATION_FOCUS_IN: focus=true
func _blocked(pos:Vector2i)->bool:
    return absi(pos.x)>4500 or pos.y>500 or pos.y< -5300 or (absi(pos.x)<=800 and pos.y>= -1900 and pos.y<= -1100)
func _physics_process(_dt:float):
    tick+=1
    for pair in records.get(tick,[]):
        var event:=InputEventKey.new()
        event.physical_keycode=KEYS[pair[0]]
        event.pressed=pair[1]
        Input.parse_input_event(event)
    Input.flush_buffered_events()
    var down:Dictionary={}
    var press:Dictionary={}
    for key in KEYS:
        down[key]=focus and Input.is_action_pressed(key)
        press[key]=down[key] and not held.get(key,false)
    held=down.duplicate()
    var ev:Array=[]
    facing=posmod(facing+int(press.turn_right)-int(press.turn_left),4)
    var fwd:int=int(down.forward)-int(down.back)
    var side:int=int(down.right)-int(down.left)
    var dir:Vector2i=DIRS[facing]
    var move=(dir*fwd+Vector2i(-dir.y,dir.x)*side)*(71 if fwd!=0 and side!=0 else 100)
    for v in [Vector2i(move.x,0),Vector2i(0,move.y)]:
        if v!=Vector2i.ZERO and _blocked(p+v):
            if not ev.has("blocked"): ev.append("blocked")
        else: p+=v
    if press.interact:
        if (Vector2i(2000,-3000)-p).length_squared()<=360000:
            if not valve: valve=true;ev.append("valve")
        else: ev.append("interact-rejected")
    cooldown=maxi(cooldown-1,0)
    if press.attack and clock<0 and cooldown==0:
        clock=0;hit=false;pinned_strike=strike_begin;ev.append("attack")
    if clock>=0:
        if freeze>0: freeze-=1
        else:
            var d=Vector2i(2000,-3900)-p
            if not hit and clock>=pinned_strike and clock<8 and (d.x*dir.x+d.y*dir.y)>0 and absi(d.x*dir.y-d.y*dir.x)<=400 and d.length_squared()<=1210000 and hp>0:
                hp-=1;hit=true;freeze=1;ev.append("contact");ev.append("damage")
            clock+=1
            if clock>=18: clock=-1;cooldown=3
    _view()
    if trace: trace.store_line(JSON.stringify({"tick":tick,"x_mm":p.x,"z_mm":p.y,"valve":valve,"hp":hp,"facing":facing,"events":ev,"focus":focus}))
    if tick==capture_tick and not capture_path.is_empty():
        if DisplayServer.get_name()=="headless":push_error("capture requires renderer");get_tree().quit(4);return
        set_physics_process(false)
        await RenderingServer.frame_post_draw
        var result=get_viewport().get_texture().get_image().save_png(capture_path)
        print("GODOT_CAPTURE rc=",result," tick=",tick)
        set_physics_process(true)
        if result!=OK:get_tree().quit(5);return
    if stop_tick>0 and tick>=stop_tick:
        if trace: trace.flush()
        print("GODOT_ROUTE_DONE tick=",tick," normal-prescribed")
        get_tree().quit()
