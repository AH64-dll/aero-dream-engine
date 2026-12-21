"""Run ordinary player input on chosen built executable; never sets a player position or HP.
Does not prove visual output or independent discovery. Writes no game data outside temp.
"""
import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve()
def run(*args):return json.loads(subprocess.check_output([str(exe),'demo',*map(str,args)]))
with tempfile.TemporaryDirectory() as tmp:
 d=Path(tmp);reference=None;hashes=set()
 for n in range(100):
  trace=d/f'case{n}.ndjson';summary=run('--ticks',95,'--trace',trace);raw=trace.read_bytes()
  seq=[json.loads(r) for r in raw.splitlines()]
  evs=[(r['tick'],e['kind']) for r in seq for e in r['events']]
  assert evs[0]==(1,'InteractRejected') and (11,'Blocked') in evs
  assert [(t,k) for t,k in evs if k=='Valve']==[(59,'Valve')]
  assert [t for t,k in evs if k.startswith('Hit {')]==[66]
  assert summary['hp']==29 and summary['valve'] and summary['x_mm']==2000 and summary['z_mm']==-3000
  if reference is None:reference=raw
  else:assert raw==reference
  hashes.add(summary['hash'])
 mid=d/'mid.json';run('--ticks',63,'--save',mid);resumed=d/'resumed.ndjson';s=run('--ticks',32,'--load',mid,'--trace',resumed)
 assert s['hash'] in hashes and resumed.read_bytes().splitlines()==reference.splitlines()[63:]
 # Two different failure conditions. Never inject a hit; every case is the CLI's ordinary input stream.
 normal=Path('scenarios/lobby-normal.tsv').read_text()
 for label,actions,hp,valve in [('miss','1 attack down\n2 attack up\n',30,False),('interrupt',normal+'63 interrupt down\n64 interrupt up\n',30,True)]:
  inputs=d/f'{label}.tsv';inputs.write_text(actions);trace=d/f'{label}.ndjson';s=run('--input',inputs,'--ticks',95,'--trace',trace);assert s['hp']==hp and s['valve']==valve
  events=[x['kind'] for r in trace.read_text().splitlines() for x in json.loads(r)['events']]
  assert not any(e.startswith('Hit {') for e in events)
  assert any(x.startswith('Miss {') for x in events) if label=='miss' else 'Interrupted' in events
 print(json.dumps({'scope':'engine ordinary input, scripted not discovery, no visual attestation','runs':100,'trace_sha256':hashlib.sha256(reference).hexdigest(),'independent_end_hashes':len(hashes),'tick63_restore_matches_64_to_95':True,'remote_use_refused':1,'blocked_first_tick':11,'valve_tick':59,'single_contact_tick':66,'negative_miss_and_interrupt_no_damage':True},indent=2))
