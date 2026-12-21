"""Start an isolated independent Godot 4 implementation of the published adventure frames and normal controls."""
import pathlib,subprocess,sys,shutil,stat,os,json,argparse,hashlib
root=pathlib.Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--out',required=True,type=pathlib.Path);p.add_argument('--input',type=pathlib.Path,default=root/'fixtures/gameplay/adventure/scripted-normal.csv');p.add_argument('--interactive',action='store_true');p.add_argument('--authored-rules',type=pathlib.Path,help='G normal prior-to-launch data in isolated project');p.add_argument('--author-edits',type=pathlib.Path,help='G+ only optional development adapter, never player-specified state');p.add_argument('--compare-rust-events',type=pathlib.Path)
p.add_argument('--content-profile',type=pathlib.Path,default=root/'fixtures/content/src/scene-profile.json',help='G normal prior-to-launch authored profile')
p.add_argument('--content-reimports',type=pathlib.Path,help='G bounded test driver for native candidate validation, not player input')
p.add_argument('--observe-content',help='comma-separated ordinary-input ticks to record nodes and actual camera')
p.add_argument('--capture-godot',action='store_true',help='require a native display for 31 real viewport captures per observed tick')
a=p.parse_args();out=a.out.resolve()
if a.capture_godot and (not a.observe_content or a.interactive):p.error('--capture-godot needs a tape and --observe-content')
if a.content_reimports and a.author_edits:p.error('G+ uses author operations, rather than G resource reimport')
out.mkdir(parents=True,exist_ok=False);project=out/'game';shutil.copytree(root/'baselines/godot-adventure',project);shutil.copy(root/'fixtures/gameplay/adventure/rooms.csv',project)
shutil.copyfile(a.content_profile,project/'scene-profile.json')
shutil.copyfile(root/'fixtures/content/src/held-decor.json',project/'held-decor.json')
if a.content_reimports:shutil.copyfile(a.content_reimports,project/'isolated-content-reimports.json')
if a.authored_rules:shutil.copyfile(a.authored_rules,project/'authored-rules.json')
if a.author_edits:
    shutil.copyfile(root/'baselines/tooling/campaign_plus.gd',project/'campaign_plus.gd')
    shutil.copyfile(a.author_edits,project/'isolated-author-operations.json')
    tsc=project/'world.tscn';tsc.write_text(tsc.read_text().replace('res://world.gd','res://campaign_plus.gd'))
env=dict(os.environ,HOME=str(out/'home'),XDG_CACHE_HOME=str(out/'cache'),XDG_DATA_HOME=str(out/'user'),XDG_CONFIG_HOME=str(out/'config'));[pathlib.Path(env[k]).mkdir() for k in ('HOME','XDG_CACHE_HOME','XDG_DATA_HOME','XDG_CONFIG_HOME')]
cmd=['godot','--path',str(project)]
if not a.interactive:
    view_args=['--resolution','1920x1080','--disable-vsync'] if a.capture_godot else ['--headless']
    cmd+=['--fixed-fps','60',*view_args,'--audio-driver','Dummy','--','--input='+str(a.input.resolve()),'--trace='+str(out/'events.ndjson'),'--result='+str(out/'result.json')]
    if a.observe_content:cmd+=['--content-observe='+a.observe_content,'--content-output='+str(out)]
    if a.capture_godot:cmd+=['--content-capture']
with (out/'stdout.log').open('w') as log:q=subprocess.run(cmd,env=env,stdout=log,stderr=log,timeout=None if a.interactive else (240 if a.capture_godot else 20))
assert q.returncode==0,(q.returncode,(out/'stdout.log').read_text()[-600:])
assert 'SCRIPT ERROR:' not in (out/'stdout.log').read_text(),'Godot reported a script error'
if not a.interactive:
 ev=[json.loads(s) for s in (out/'events.ndjson').read_text().splitlines()]
 result=json.loads((out/'result.json').read_text());print(result)
 if a.compare_rust_events:
    rust=json.loads(a.compare_rust_events.read_text());assert ev==rust,(len(ev),len(rust),next(((i,x,y) for i,(x,y) in enumerate(zip(ev,rust)) if x!=y),'length'));print(f'{len(ev)} exact ordered cross-engine events matched')
 print('Godot viewport readback, not physical display, hearing or agent discovery.' if a.capture_godot
       else 'Headless ordinary-input proof only; no rendered Godot pixels, audio or agent-discovery result.')
