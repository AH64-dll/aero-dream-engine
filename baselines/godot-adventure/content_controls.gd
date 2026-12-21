extends RefCounted
## Independent Godot authoring adapter for the originally authored shared scene profile.
## No virtual player, no arbitrary after-state writes. Observer is development/test-only.
const PROFILE_PATH := "res://scene-profile.json"
const DECOR_PATH := "res://held-decor.json"
const KEYS := ["schema", "drain_target", "use_radius_mm", "street_cutoff_m", "broken_chair", "chair_roughness"]
const ARRAYS := ["neighborhood", "broken_sky", "secondary_chair"]
var profile: Dictionary
var authored: Dictionary
var requested: Dictionary
var reimports: Dictionary
var receipts: Array
var revision := 1
var out := ""
var capture := false

func _read(path: String) -> Dictionary:
    var fh := FileAccess.open(path, FileAccess.READ)
    if not fh or fh.get_length() > 4096:
        return {}
    var data = JSON.parse_string(fh.get_as_text())
    return data if data is Dictionary else {}

static func scalar(n, low: float, high: float, integral := false) -> bool:
    return (n is int or n is float) and is_finite(float(n)) and float(n) >= low and float(n) <= high and (not integral or float(n) == floorf(float(n)))

static func error_at(code: String, key: String, detail: String) -> Dictionary:
    return {"code": code, "field": key, "asset": "adventure.scene-profile", "source": "scene-profile.json", "detail": detail}

func validate(candidate: Dictionary, room_rows: Array) -> Dictionary:
    for k in candidate:
        if not k in KEYS:
            return error_at("unknown-field", str(k), "not an authored profile field")
    for k in KEYS:
        if k != "chair_roughness" and not candidate.has(k):
            return error_at("invalid-schema", k, "required field")
    if not scalar(candidate.get("schema"), 1, 1, true):
        return error_at("wrong-version", "schema", "expected schema 1")
    if not candidate.get("drain_target") is String:
        return error_at("invalid-value", "drain_target", "expected ID")
    var found := false
    for row in room_rows:
        if row.room == "deep-end" and row.id == candidate.drain_target and row.kind == "portal":
            found = true
    if not found:
        return error_at("missing-reference", "drain_target", candidate.drain_target)
    if not scalar(candidate.use_radius_mm, 100, 1400, true):
        return error_at("out-of-range", "use_radius_mm", "[100,1400] mm")
    if not scalar(candidate.street_cutoff_m, .25, 200):
        return error_at("out-of-range", "street_cutoff_m", "[0.25,200] metres")
    if not candidate.broken_chair is bool:
        return error_at("invalid-value", "broken_chair", "expected boolean")
    if not scalar(candidate.get("chair_roughness", .25), 0, 1):
        return error_at("out-of-range", "chair_roughness", "[0,1]")
    return {}

func load_base(world_rows: Array) -> Dictionary:
    profile = _read(PROFILE_PATH)
    var check := validate(profile, world_rows)
    if not check.is_empty():
        return check
    profile["chair_roughness"] = profile.get("chair_roughness", .25)
    authored = _read(DECOR_PATH)
    if authored.size() != 4 or not scalar(authored.get("schema"), 1, 1, true):
        return error_at("invalid-schema", "schema", "decor schema")
    var ids := {}
    for row in world_rows:
        ids[row.id] = true
    for group in ARRAYS:
        if not authored.get(group) is Array or authored[group].is_empty() or authored[group].size() > 30:
            return error_at("invalid-schema", group, "decor list")
        for row in authored[group]:
            if not row is Dictionary or row.size() != 4 or not row.get("id") is String or row.id.is_empty() or ids.has(row.id):
                return error_at("invalid-schema", group, "decor ID")
            ids[row.id] = true
            for key in ["center", "size", "srgb"]:
                var x = row.get(key)
                if not x is Array or x.size() != 3:
                    return error_at("invalid-schema", key, row.id)
                for n in x:
                    var ok := scalar(n, -30, 30) if key == "center" else (scalar(n, .005, 8) if key == "size" else scalar(n, 0, 255, true))
                    if not ok: return error_at("out-of-range", key, row.id)
    return {}

func observe(spec: String) -> bool:
    for t in spec.split(","):
        if not t.is_valid_int() or not scalar(int(t), 1, 100000, true) or requested.has(int(t)):
            return false
        requested[int(t)] = true
    return requested.size() <= 10

func register_reimports(spec: Dictionary) -> bool:
    for t in spec:
        if not str(t).is_valid_int() or not scalar(int(t), 1, 100000, true) or not spec[t] is Dictionary or reimports.has(int(t)):
            return false
        reimports[int(t)] = spec[t]
    return reimports.size() <= 10

func _digest() -> String:
    return JSON.stringify(profile).sha256_text()

func apply(next: Dictionary, expected: int, at: int, world, mode: String) -> bool:
    var prev := _digest()
    var before: int = world.use_radius
    var check := validate(next, world.world_data) if expected == revision else error_at("stale-revision", "revision", "current content no longer matches")
    if check.is_empty():
        var profile_radius_before := int(profile.use_radius_mm)
        profile = next.duplicate(true)
        profile["chair_roughness"] = profile.get("chair_roughness", .25)
        # Do not discard a separately authored ordinary rule when only decor changed.
        if int(profile.use_radius_mm) != profile_radius_before:
            world.use_radius = int(profile.use_radius_mm)
        revision += 1
        world._build_content()
    receipts.append({"before_tick": at, "mode": mode, "accepted": check.is_empty(), "problem": check,
        "revision": revision, "old": prev, "new": _digest(), "old_radius_mm": before, "radius_mm": world.use_radius,
        "drain_target": profile.drain_target})
    return check.is_empty()

func apply_profile_patch(patch: Dictionary, expected: int, at: int, world) -> bool:
    var next := profile.duplicate(true)
    for k in patch: next[k] = patch[k]
    if patch.is_empty() or patch.size() > 5 or patch.has("schema"):
        receipts.append({"before_tick": at, "mode": "staged", "accepted": false, "problem": error_at("batch-size", "edits", "1..5 editable fields"), "revision": revision,
            "old": _digest(), "new": _digest(), "old_radius_mm": world.use_radius, "radius_mm": world.use_radius, "drain_target": profile.drain_target})
        return false
    return apply(next, expected, at, world, "staged")

func before_step(world):
    if reimports.has(world.tick):
        apply(reimports[world.tick], revision, world.tick, world, "resource-reimport")

static func _v(a: Array) -> Vector3:
    return Vector3(float(a[0]), float(a[1]), float(a[2]))

func build(world):
    var area: String = world.AR[world.area]
    var active: Array = []
    if area == "neighborhood":
        active = authored.neighborhood.duplicate()
    elif area == "broken-sky":
        active = authored.broken_sky.duplicate()
        if profile.broken_chair: active.append_array(authored.secondary_chair)
        if world.meshes.has("reflecting-chair"):
            world.meshes["reflecting-chair"].material_override.roughness = float(profile.chair_roughness)
    for group in ARRAYS:
        for d in authored[group]:
            if world.meshes.has(d.id):
                var stale: MeshInstance3D = world.meshes[d.id]
                world.scenery.remove_child(stale)
                stale.queue_free()
                world.meshes.erase(d.id)
    for desc in active:
        var rgb: Array = desc.srgb
        var node: MeshInstance3D = world._mesh(_v(desc.center), _v(desc.size), Color8(int(rgb[0]),int(rgb[1]),int(rgb[2])), false)
        world.meshes[desc.id] = node

func visibility(world):
    if world.meshes.has("street-hours"):
        var target: Node3D = world.meshes["street-hours"]
        var visible_distance := float(profile.street_cutoff_m)
        target.visible = world.cam.global_position.distance_squared_to(target.global_position) <= visible_distance * visible_distance

static func _xyz(v: Vector3) -> Array:
    return [v.x, v.y, v.z]

func _witness(world, node: MeshInstance3D) -> Dictionary:
    var camera: Camera3D = world.cam
    var clips := 0
    var reaches_target := 0
    var blockers := {}
    var aabb := node.get_aabb()
    # Conservative actual scene AABBs, not a substitute for colored pixels or material parity.
    # Distinct interior face points test more than an object-center ray; all transforms are runtime.
    for iy in range(5):
        for ix in range(7):
            var pt := node.to_global(aabb.position + aabb.size * Vector3((ix+.5)/7, (iy+.5)/5, .55))
            if not camera.is_position_in_frustum(pt):
                continue
            clips += 1
            var best := (pt - camera.global_position).length_squared()
            var first := ""
            for id in world.meshes:
                var other: MeshInstance3D = world.meshes[id]
                if node == other or not other.is_visible_in_tree():
                    continue
                var hit = other.get_aabb().intersects_segment(other.to_local(camera.global_position), other.to_local(pt))
                if hit is Vector3:
                    var d := camera.global_position.distance_squared_to(other.to_global(hit))
                    if d < best:
                        best = d
                        first = id
            if first.is_empty(): reaches_target += 1
            else: blockers[first] = int(blockers.get(first, 0)) + 1
    var screen := camera.unproject_position(node.global_position)
    return {"visible": node.is_visible_in_tree(), "witness": reaches_target, "frustum": clips, "blockers": blockers,
        "projected_px": [screen.x,screen.y], "position": _xyz(node.global_position), "extent": _xyz(aabb.size)}

func observe_frame(world):
    if not requested.has(world.tick):
        return
    var ids := []
    var obs := {}
    for id in world.meshes:
        var node: MeshInstance3D = world.meshes[id]
        if node.is_visible_in_tree(): ids.append(id)
        if id in ["street-hours", "street-hours-post", "bs-review-pier"] or id.begins_with("bs-chair-"):
            obs[id] = _witness(world, node)
    ids.sort()
    var size: Vector2 = world.get_viewport().get_visible_rect().size
    var view := {
        "tick": world.tick, "area": world.AR[world.area], "position": [world.pos.x,world.y,world.pos.y],
        "facing": world.facing, "valves": world.valves.size(), "memories": world.memories.size(),
        "camera_eye": _xyz(world.cam.global_position), "camera_forward": _xyz(-world.cam.global_basis.z),
        "camera_fov": world.cam.fov, "viewport": [size.x,size.y], "profile": _digest(), "revision": revision,
        "active_mesh_instance_ids": ids, "projection": obs,
    }
    if capture:
        if DisplayServer.get_name() == "headless":
            push_error("native display required for PNG readback");world.get_tree().quit(7);return
        var rows := []
        for i in range(31):
            RenderingServer.force_draw(true)
            var img: Image = world.get_viewport().get_texture().get_image()
            if not img or img.is_empty() or img.get_size() != Vector2i(size):
                push_error("no current Godot viewport capture");world.get_tree().quit(7);return
            var n := "capture-%06d-%02d.png" % [world.tick, i]
            if img.save_png(out.path_join(n)) != OK:
                push_error("capture write refused");world.get_tree().quit(7);return
            rows.append(n)
        view["captures"] = rows
        view["renderer"] = RenderingServer.get_video_adapter_name()
    var result := FileAccess.open(out.path_join("scene-%06d.json" % world.tick), FileAccess.WRITE)
    if result: result.store_string(JSON.stringify(view)+"\n")
    else: push_error("content proof file write failed");world.get_tree().quit(7)

func finish():
    if out.is_empty(): return
    var results := FileAccess.open(out.path_join("content-edits.json"), FileAccess.WRITE)
    if results: results.store_string(JSON.stringify(receipts)+"\n")
