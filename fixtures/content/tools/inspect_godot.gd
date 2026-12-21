extends SceneTree

# Independent import as normal Godot GLTF APIs and PNG loader; no engine-specific shortcuts.
func reject(msg):
	printerr(msg)
	quit(1)

func _initialize():
	var path=OS.get_cmdline_user_args()[0]
	var doc=GLTFDocument.new()
	var data=GLTFState.new()
	var err=doc.append_from_file(path.path_join("signal-lamp.glb"),data)
	if err!=OK:
		reject("GLB import returned %d" % err)
		return
	var instance=doc.generate_scene(data)
	if instance==null:
		reject("null scene")
		return
	get_root().add_child(instance)
	var meshes=instance.find_children("*","MeshInstance3D",true,false)
	var rigs=instance.find_children("*","Skeleton3D",true,false)
	var players=instance.find_children("*","AnimationPlayer",true,false)
	if meshes.size()!=1 or rigs.size()!=1 or players.size()!=1:
		reject("Unexpected mesh/rig/motion counts")
		return
	var mesh=meshes[0].mesh
	var r=rigs[0]
	var anim=players[0].get_animation("pulse")
	var image=Image.load_from_file(path.path_join("garden-stack.png"))
	if mesh.surface_get_array_len(0)!=24 or r.get_bone_count()!=2 or anim==null or not is_equal_approx(anim.length,1.0) or image.get_size()!=Vector2i(64,16):
		reject("unexpected imported values")
		return
	var material=mesh.surface_get_material(0)
	if not material is StandardMaterial3D or not is_equal_approx(material.metallic,0.12) or not is_equal_approx(material.roughness,0.25):
		reject("unexpected original material")
		return
	var counts:Array[int]=[]
	for tile in range(4):
		var count := 0
		for y in range(16):
			for x in range(16):
				count += int(image.get_pixel(tile*16+x,y).a>0)
		counts.append(count)
	if counts!=[112,88,68,52]:
		reject("unexpected decoded stack alpha")
		return
	print("original_godot_metallic=",material.metallic," roughness=",material.roughness," original_png_opaque=",counts)
	print("actual_godot_glb_mesh_vertices=",mesh.surface_get_array_len(0)," rig_bones=",r.get_bone_count()," clip_s=",anim.length," bounds=",mesh.get_aabb()," image_extent=",image.get_size())
	quit(0)
