"""Hold the same position/control input for both builds; make no direct changes to gameplay state."""
import argparse,pathlib,tempfile,subprocess,os,json
p=argparse.ArgumentParser();p.add_argument('binary',type=pathlib.Path);p.add_argument('promoted',type=pathlib.Path);a=p.parse_args();root=pathlib.Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as d:
 out={}
 for leg in ('old','new'):
  trace=pathlib.Path(d)/(leg+'.ndjson');env=dict(os.environ);env.pop('AERO_CONTENT_SOURCE',None)
  if leg=='new':env['AERO_CONTENT_SOURCE']=str(a.promoted.resolve())
  subprocess.run([a.binary.resolve(),'demo','--input',root/'integration/boundary-retreat.tsv','--ticks','95','--trace',trace],env=env,check=True,stdout=subprocess.DEVNULL)
  r=list(map(json.loads,trace.read_text().splitlines()));out[leg]={'hits':[i['tick'] for i in r if any(e['kind'].startswith('Hit {') for e in i['events'])],'hp':r[-1]['hp'],'pose66':[r[65]['x_mm'],r[65]['z_mm']]}
 assert out['old']['hits']==[66] and out['new']['hits']==[] and out['old']['hp']==29 and out['new']['hp']==30 and out['old']['pose66']==out['new']['pose66'],out
 print(json.dumps(out))
