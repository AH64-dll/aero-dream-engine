"""Independent black-box G1/G2 expected cases for eventual cooker CLI. No write to engine or caller's source.
CLI contract under review: aero-cook cook SOURCE CACHE; inspect SOURCE ID.
"""
import hashlib, os, pathlib, subprocess, sys, tempfile
def run(argv, code=0):
 p=subprocess.run(argv,capture_output=True,text=True)
 assert p.returncode==code,(argv,p.stdout,p.stderr)
 return p.stdout
def mutate(text):
 find='lobby.valve.pose\ttransform'
 return '\n'.join(row.replace('position=2,1,-3','position=2.1,1,-3') if row.startswith(find) else row for row in text.split('\n'))
def source_hash(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 binary,master=map(pathlib.Path,sys.argv[1:3]);master=master.absolute();binary=binary.absolute()
 original=master.read_text();master_hash=source_hash(master)
 with tempfile.TemporaryDirectory() as stage:
  tmp=pathlib.Path(stage);source=tmp/'edit.aero';source.write_text(original)
  cache=tmp/'cache'
  first=run([binary,'cook',source,cache]);second=run([binary,'cook',source,cache])
  assert 'written=31' in first and 'hits=31' in second and 'written=0' in second
  source.write_text(mutate(original));third=run([binary,'cook',source,cache])
  assert 'written=5' in third and 'hits=26' in third
  changed={r[6:] for r in third.splitlines() if r.startswith('wrote\t')}
  assert changed=={'lobby','lobby.valve','lobby.valve.pose','lobby.valve.collider','lobby.valve.trigger'}
  print("first",first.splitlines()[0],"unchanged",second.splitlines()[0],"move_valve",third.splitlines()[0],"objects",sorted(changed))
 assert source_hash(master)==master_hash
if __name__=='__main__': main()
