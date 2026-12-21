"""Run the exact uploaded pure rule predicate (not its loader) in a fresh Rust binary.
Call from repo root, with engine's pinned cargo/rustc on PATH. No patient/source data.
Accept archive path and optional report directory, where failed rows are kept.
"""
from pathlib import Path
import argparse, subprocess, zipfile,tempfile,hashlib
P=argparse.ArgumentParser();P.add_argument("archive",type=Path);P.add_argument("report",type=Path);a=P.parse_args();a.report.mkdir(parents=True,exist_ok=True)
with zipfile.ZipFile(a.archive) as z: tmpl=z.read("template.rs").decode()
start=tmpl.index("pub fn step");end=tmpl.index("pub fn apply");body=tmpl[start:end]
assert hashlib.sha256(body.encode()).hexdigest()=="5b5db0a8f357bdf06d1cb0b013f84c22cfc5d0c0c2996302d0bd1ce1ec5ba60f", "changed oracle: inspect before running"
with tempfile.TemporaryDirectory() as d:
 d=Path(d);oracle=[]
 for rev in (1,2):
  source='struct Event{mask:u32,tick:u32,closing:u32,hp:u32,damage:u32}\nconst BAD:bool=false;\nconst BONUS:u32='+str(rev-1)+';\n'+body+'''
fn main(){for m in 0..32{for t in [9,10,11]{for dmg in [1,2]{let h=step(&Event{mask:m,tick:t,closing:10,hp:30,damage:dmg});println!("REV,{m},{t},10,30,{dmg},{h}")}}}}
'''.replace('REV',str(rev));(d/'oracle.rs').write_text(source)
  subprocess.run(['rustc','-A','private_interfaces','--edition','2021',str(d/'oracle.rs'),'-o',str(d/'oracle')],check=True)
  oracle.extend(subprocess.check_output([str(d/'oracle')]).decode().splitlines())
actual=subprocess.check_output(['cargo','run','--offline','--quiet','--manifest-path','simulation/Cargo.toml','--example','k3-vectors']).decode().splitlines()
from itertools import zip_longest
bad=[repr((i,x,y)) for i,(x,y) in enumerate(zip_longest(oracle,actual)) if x!=y]
(a.report/'oracle-mismatches.txt').write_text('\n'.join(bad)+'\n' if bad else '')
(a.report/'oracle-comparison.csv').write_text('revision,mask,tick,closing,hp,damage,outcome\n'+'\n'.join(actual)+'\n')
print(f'{len(actual)} real outputs vs {len(oracle)} immutable plan reference outputs; {len(bad)} failed rows. Executed predicate SHA256: '+hashlib.sha256(body.encode()).hexdigest())
assert len(actual)==len(oracle)==384 and not bad
