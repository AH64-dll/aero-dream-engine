"""Summarize native per-frame diagnostic logs; never infer NVML budget or blind quality."""
import csv,json,math,sys
from pathlib import Path
p=Path(sys.argv[1]); doc=json.loads((p/'DEVICE.json').read_text())
if 'failure' in doc: raise SystemExit('refused: '+doc['failure'])
result={'decision':'unscored until machine power, quality, target driver, equivalent G/G+ and usable budget verified', 'scope':doc['observed']['measurement'],'arms':[]}
def stats(xs):
 s=sorted(xs)
 return {'n':len(s),**{f'p{v}':s[max(0,math.ceil(len(s)*v/100)-1)] if s else None for v in (50,95,99)},'max':max(s,default=None)}
for nm in ('readback-off','readback-on'):
 rows=list(csv.DictReader((p/(nm+'.csv')).open()))
 arm={'capture_mode':nm,'rows':len(rows),'statistics_ms':{}}
 for season,subset in [('all',rows),('cold',[r for r in rows if r['cold_or_transition']=='cold']),('transitions',[r for r in rows if r['cold_or_transition']=='transition']),('warm-traversal',[r for r in rows if r['cold_or_transition']=='traversal' and float(r['wall_seconds'])>=10])]:
  arm['statistics_ms'][season]={c:stats([float(r[c])/unit for r in subset if r[c]!='']) for c,unit in [('entire_frame_us',1000),('cpu_tick_us',1000),('scene_build_us',1000),('cpu_gl_submit_us',1000),('fence_wait_us',1000),('readback_us',1000),('gpu_sky_ns',1e6),('gpu_geometry_ns',1e6),('gpu_overlay_ns',1e6)]}
 arm['worst5']=[{'frame':r['frame'],'area':r['area'],'route_tick':r['route_tick'],'ms':int(r['entire_frame_us'])/1000} for r in sorted(rows,key=lambda r:int(r['entire_frame_us']),reverse=True)[:5]]
 result['arms'].append(arm)
(p/'profile-summary.json').write_text(json.dumps(result,indent=2)+'\n')
