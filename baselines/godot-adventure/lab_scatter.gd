extends Node3D
# Ordinary visual proxy for the real seeded Dream Lab effect.
# Same dimensions and trajectories as R's procedural motes; not matched optics.
var motes:Array[MeshInstance3D]=[]
func render_phase(age:int,duration:int,seed:int):
    visible=age>=0 and age<duration
    if not visible:return
    if motes.is_empty():
        for i in range(25):
            var m:=MeshInstance3D.new()
            m.mesh=SphereMesh.new()
            var material:=StandardMaterial3D.new()
            material.albedo_color=Color8(243,160,187) if i%3==0 else Color8(140,235,217)
            material.emission_enabled=i%3!=0
            material.emission=material.albedo_color
            material.metallic=.38 if i%3==0 else .0
            m.material_override=material
            add_child(m);motes.append(m)
    var t=float(age)/float(duration)
    var lift=sin(PI*t)
    for m in motes:
        var q:Array[float]=[]
        for i in range(3):
            seed=(seed*1664525+1013904223)&0xffffffff
            q.append(float(seed>>8)/16777216.*2.-1.)
        var a=q[0];var b=q[1];var c=q[2]
        m.position=Vector3(a*.28+lift*a*(.72+t),.68+b*.20+lift*(.43+b*.49),-2.2+c*.24+lift*c*.77)
        var s=.036+.048*(.5+.5*b)
        m.scale=Vector3(s,s*.76,s)
