extends "res://world.gd"
# Opt-in G+ experiment only. No state or outcome setter; role-bound local author schedule
# is staged by the launcher, separate from the game's normal keyboard action tape.
var operations:Dictionary={}
func _ready():
    super()
    var items=JSON.parse_string(FileAccess.get_file_as_string("res://isolated-author-operations.json"))
    if not items is Array or items.size()>100:push_error("invalid author operations");get_tree().quit(4);return
    for item in items:
        if not item is Dictionary or not _integer(item.get("before_tick")) or not _integer(item.get("expected_revision")):push_error("invalid author metadata");get_tree().quit(4);return
        var t=int(item.get("before_tick",0))
        if t<1 or operations.has(t):push_error("duplicate or invalid activation tick");get_tree().quit(4);return
        operations[t]=item
func _physics_process(dt):
    if operations.has(tick+1):
        var e=operations[tick+1]
        if e.has("profile_patch"):
            var patch=e.get("profile_patch")
            if not patch is Dictionary or e.has("edit"):
                push_error("invalid profile group");get_tree().quit(4);return
            content.apply_profile_patch(patch,int(e.get("expected_revision",0)),tick+1,self)
            super(dt)
            return
        var data=e.get("edit",{})
        if int(e.get("expected_revision",0))!=versus_revision or not data is Dictionary or data.is_empty():
            push_error("refused development rule edit");get_tree().quit(4);return
        if not _apply_rule_group(data):push_error("unknown field or invalid bounds");get_tree().quit(4);return
        versus_revision+=1
    super(dt)
