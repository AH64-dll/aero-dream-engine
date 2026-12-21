import json,base64,zipfile,hashlib
from pathlib import Path
o=Path("outputs")
e=o/"Evidence"
def pic(name,title):
 data=base64.b64encode(Path("work/png",name+".png").read_bytes()).decode()
 return f'<figure><img alt="{title}" src="data:image/png;base64,{data}"><figcaption>{title}</figcaption></figure>'
def results(path): return json.loads((e/path).read_text())['results']
a,b,c=[results(x) for x in ('before.json','logs/performance.json','logs/repeat.json')]
page="""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Aero Dream | Engine audit</title>
<style>
*{box-sizing:border-box}body{margin:auto;max-width:1020px;padding:5vw 4vw;background:#101625;color:#e5ecf7;font:17px/1.58 system-ui}h1,h2,h3{line-height:1.16}h1{font-size:clamp(38px,6vw,68px);letter-spacing:-.05em;margin:.25em 0}h2{margin:2em 0 .6em;font-size:29px;color:#bac7ff}h3{color:#9de5d6}p,li{max-width:80ch}li{margin:.6em 0}small,figcaption{color:#b5c1d9}figure{margin:0}img{width:100%;display:block;border-radius:6px}figcaption{padding:6px 0 14px}.grid{display:grid;grid-template-columns:1fr 1fr;gap:14px}.flag{letter-spacing:.13em;font-weight:650;color:#92e3ce;font-size:13px}.lead{font-size:21px}.scroll{overflow:auto}table{width:100%;font-size:15px;border-collapse:collapse;text-align:right;font-variant-numeric:tabular-nums}td,th{white-space:nowrap;border-bottom:1px solid #39415a;padding:8px}td:first-child,th:first-child{text-align:left}.ok{color:#96ead7}.fail{color:#ffc595}code,pre{font-size:14px;overflow-wrap:anywhere}pre{padding:18px;background:#202b40;white-space:pre-wrap}a{color:#a7d4ff}@media(max-width:650px){.grid{grid-template-columns:1fr}}@media print{body{background:white;color:#141b30}h2,h3,.flag,small,figcaption,.ok,.fail,a{color:#234769}pre{background:#eee}figure,tr{break-inside:avoid}}
</style>
<div class=flag>ENGINE AUDIT &nbsp; / &nbsp; 21 DEC 2026 &nbsp; / &nbsp; LINUX x86-64</div>
<h1>Aero Dream</h1>
<p class=lead>Usable for small, atmospheric 3D scenes. The compatibility build passed its functional checks. Native Rattle builds and smooth performance on the intended hardware remain open.</p>
"""+pic("deep-end","Deep End · 640 × 360 calibration frame from the supplied renderer")+"""
<h2>What the engine can do</h2>
<p>The source combines a reusable 3D renderer, simulation and tools with a specific six-room adventure and a separate lobby. It can draw real depth-tested geometry, animate a procedural sky and water, shade different materials, mix audio, replay inputs and restore state. The working scenes suit stylized exploration, puzzles and compact interiors.</p>
<p>For an unrelated project, expect engineering work. Scene construction, room transitions, rules and Studio operations refer directly to the supplied campaign. The tested workflow edits that world and its data. It does not establish a general scene editor, arbitrary character animation pipeline or large open-world streaming.</p>
<h2>What the frames show</h2>
<div class=grid>"""+''.join(pic(n,t) for n,t in [('dream-lab','Dream Lab'),('broken-sky','Broken Sky'),('neighborhood','Neighborhood'),('lullaby','Lullaby'),('arcade','Arcade'),('deep-end-under','Underwater diagnostic')])+"""</div>
<p>The pastel horizons, slow sky movement, sparse silhouettes and floating geometry already support the dreamy direction. Flat surfaces, hard edges and limited contact shading make objects look detached in some scenes. The water uses an analytical effect and reflections use a procedural environment. These are fixed evaluation cameras. They do not establish the quality of every player view.</p>
<p>For a stronger sense of depth, start with subtle contact shadows, edge smoothing and scene-specific fog. Keep the reduced-motion mode. All six calibration scenes changed over time and stayed steady in that mode.</p>
<div class=grid>"""+pic('baseline','Controlled depth scene · original')+pic('fog','Same view · fog enabled')+"""</div>
<p>Fog changed 7,488 of 7,488 far-region pixels and zero of 400 near-control pixels. The intentionally broken shader was rejected. A stale frame was refused and rollback retained the previous picture.</p>
<h2>Repairs verified</h2>
<ul><li>Added the missing direct dependency on <code>//contracts</code> in <code>content/BUILD.bazel</code>. The generated compatibility build previously stopped at unresolved references.</li>
<li>Recovered five scene source files and their attribution from the <a href="https://github.com/AH64-dll/aero-dream-engine/tree/8ff8c509a33cb8372ec6cd6275ce99fdd6aec60d/fixtures/content/src/sceneart">pinned engine revision</a>. All five match the hashes in the cooked art manifest. The residency probe now locates them relative to its executable. Keep the project fixture attribution with these assets.</li>
<li>Changed the GPU mesh cache to reuse geometry across color, material and roughness changes. Those properties are already sent as draw uniforms. Replacing imported art still invalidates its meshes. This removes repeated uploads and whole-cache clearing after 1,024 variants. All 21 compared PPM files were byte-identical before and after this change.</li>
<li>Fixed a missing-argument panic in <code>cook_peer</code> and replaced obsolete Cargo feature suggestions with the actual player binary names. Added a repeatable compatibility build and regression runner.</li></ul>
<h2>Test coverage</h2>
<p><strong>78 activated cases passed</strong> across simulation (34), sessions and audio (22), content (13), rendering (6) and app behavior (3). All 11 registered tests in the developer, task and verification packages passed too. Additional probes below overlap these areas and are reported separately.</p>
<ul><li><b>Simulation and saves.</b> The scripted route finished six rooms in 1,331 ticks. A save at tick 660 resumed to the same final state and final authority sample as uninterrupted playback. Five storage cases covered failed readback, interrupted writes, stale writers, retry rewards and incompatible progress. Disk exhaustion was not tested.</li>
<li><b>Rendering.</b> Two simultaneous renderers survived ownership changes. HUD comparisons passed at 320 × 180, 800 × 450 and 1920 × 1080. A desktop run reached tick 90 through virtual X11. The lobby capture below came from the graphical player at tick 40.</li>
<li><b>Content.</b> Startup loaded 31 records. A cold cook wrote 31 objects and a warm cook wrote none. Moving a collider changed the stopping position from −1 m to −2 m. Across 100 pressure cycles, the CPU cache evicted 200 cells and finished with zero resident bytes. This measures file residency, not GPU streaming.</li>
<li><b>Studio.</b> The graphical backend returned a 640 × 360 preview, verified route events, rejected an outdated revision and persisted a bookmark after restart. The entire Tk interface was not exercised.</li>
<li><b>Sound and input.</b> Sample timing, block sizes, spatial cues, input buffering and controller mapping passed scripted tests. SDL queued and drained audio through a dummy device. A human listening test and physical controls are still needed.</li></ul>
"""+pic("lobby","Lobby · ordinary scripted input, tick 40")+"""
<h2>1080p render budget</h2>
<p>The optimized benchmark uses Mesa llvmpipe software rendering in Debian WSL2. Each row has 20 warm-up frames and 120 timed draws, without readback. Times are milliseconds. A run passes when p95 is at most 16.7 ms and p99 is at most 25 ms. The final column scores the repeat run. Lower is better.</p>
<div class=scroll><table><thead><tr><th>Scene</th><th>Before p95</th><th>Fixed p95</th><th>Repeat p95</th><th>Repeat p99</th><th>Budget</th></tr></thead><tbody>"""
for x,y,z in zip(a,b,c):
 label=str(x['props'])+' props'+(' + '+str(x['particles'])+' particles' if x['particles'] else '')
 page+=f"<tr><td>{label}</td>"+''.join(f'<td>{v:.2f}</td>' for v in [x['p95_ms'],y['p95_ms'],z['p95_ms'],z['p99_ms']])+('<td class=ok>Pass</td>' if z['pass'] else '<td class=fail>Miss</td>')+'</tr>'
page+="""</tbody></table></div>
<p>Timing varied between runs, especially at low counts. The heavy prop case benefited from geometry reuse. Dense particle scenes still draw individual sphere meshes. The next performance work should batch repeated shapes, use instancing or camera-facing particle quads, then compare frame times on the target GPU. These measurements do not predict full-game FPS.</p>
<h2>Build boundaries and rerun</h2>
<p>The ZIP contains Rust-dialect Rattle source. The pinned <a href="https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md">Rattle compiler bootstrap</a> calls for 32 GiB. WSL had about 11 GiB. The Windows checkout also encountered a reserved filename. No native Bazel build, Rattle proof check or Windows executable is claimed.</p>
<p>The compatibility script generates Cargo packages from the supplied build descriptions, strips the dialect attribute, adapts C strings, file paths, mutex and thread return types, and links the four C helpers. Debian Rust 1.85 required a crate-scoped feature switch for file locking. The SHA-256 source fingerprint identifies the local test build. It is not a signed production release. Use isolated test saves.</p>
<p>On Debian x86-64 with Cargo, rustc, Python 3, GCC, binutils, SDL2, EGL, OpenGL, OpenSSL and zlib development libraries, Xvfb, xauth and Mesa installed, run from the extracted source folder.</p>
<pre>bash audit.sh --benchmark</pre>
<p>For a quick check with the bundled Linux binaries, extract the tarball into an empty Linux directory and run there. Keep the descriptor and resources beside the executables.</p>
<pre>./aero_app_headless inspect
LIBGL_ALWAYS_SOFTWARE=1 SDL_AUDIODRIVER=dummy xvfb-run -a ./audit</pre>
<p>The source handoff notes and historical gate reports are preserved. Current logs, timings and frame hashes are in the separate evidence archive. The original Downloads ZIP is unchanged.</p></html>"""
(o/'Aero-Audit.html').write_text(page,encoding='utf8')
with zipfile.ZipFile(o/'Aero-Evidence.zip','w',zipfile.ZIP_DEFLATED) as z:
 for p in sorted(e.rglob('*')):
  if p.is_file(): z.write(p,p.relative_to(o))
for p in sorted(o.glob('Aero-*')): print(p,p.stat().st_size)
print([(x['total_shapes'],x['p95_ms'],x['pass']) for x in c])
