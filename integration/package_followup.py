"""Create the source-pinned follow-up package, using only an explicit evidence allowlist.
Use from a clean worktree of the requested branch. Run the completed package test separately.
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import stat
import subprocess
import tarfile
import zipfile

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('revision');p.add_argument('player',type=Path);p.add_argument('vendor',type=Path)
p.add_argument('evidence_manifest',type=Path,help='JSON mapping each final name to an approved local regular file')
p.add_argument('out',type=Path);a=p.parse_args()
root=Path.cwd()
inputs={}
def add(name,thing):
    path=Path(name)
    if path.is_absolute() or '..' in path.parts or not path.parts or '\\' in name or '\n' in name or name in inputs:
        raise ValueError('invalid or duplicate archive path')
    inputs[name]=thing
def h(data):
    return hashlib.sha256(data).hexdigest()
revision=subprocess.check_output(['git','rev-parse',a.revision],cwd=root,text=True).strip()
with tarfile.open(fileobj=io.BytesIO(subprocess.check_output(['git','archive',revision],cwd=root))) as source:
    for member in source.getmembers():
        if member.isdir():continue
        if not member.isfile():raise ValueError('source contains special file')
        add('source/'+member.name,(source.extractfile(member).read(),member.mode))
player=a.player.resolve().read_bytes()
if not player.startswith(b'\x7fELF'):
    raise ValueError('player must be the built Linux ELF')
add('aero-dream',(player,0o755))
add('START-HERE.md',inputs['source/integration/START-HERE.md'])
add('FOLLOW-UP.md',inputs['source/integration/FOLLOWUP.md'])
cfg='source/.cargo/config.toml'
original,mode=inputs.pop(cfg)
add(cfg,(original+b'\n[source.crates-io]\nreplace-with = "bundled-crates"\n[source.bundled-crates]\ndirectory = "vendor"\n',mode))
for f in sorted(a.vendor.rglob('*')):
    if f.is_symlink():
        raise ValueError('vendor contains symbolic link')
    if f.is_file():
        add('source/vendor/'+str(f.relative_to(a.vendor)),(f.read_bytes(),f.stat().st_mode&0o777))
for label,local in json.loads(a.evidence_manifest.read_text()).items():
    file=Path(local)
    # A release can include authorized project evidence, not a tool state or an arbitrary outside tree.
    if not file.is_file() or file.is_symlink() or not file.resolve().is_relative_to(root.parent.resolve()):
        raise ValueError('evidence must be an approved regular project file')
    add(label,(file.read_bytes(),0o644))
add('RELEASE.json',((json.dumps({'source_commit':revision,'player_sha256':h(player)},indent=2)+'\n').encode(),0o644))
sums={n:h(v[0]) for n,v in inputs.items()}
add('SHA256SUMS',(''.join(f'{d}  {n}\n' for n,d in sorted(sums.items())).encode(),0o644))
prefix='Aero Dream/'
with zipfile.ZipFile(a.out,'x') as z:
    for n,(blob,mode) in sorted(inputs.items()):
        zinfo=zipfile.ZipInfo(prefix+n,(2026,12,18,0,0,0))
        zinfo.create_system=3
        zinfo.external_attr=(stat.S_IFREG | (mode & 0o777))<<16
        z.writestr(zinfo,blob,compress_type=zipfile.ZIP_DEFLATED,compresslevel=5)
with zipfile.ZipFile(a.out) as z:
    assert z.testzip() is None
    assert all(h(z.read(prefix+n))==v for n,v in sums.items())
print(json.dumps({'archive':str(a.out),'source_commit':revision,'player':h(player),'archive_sha256':h(a.out.read_bytes()),'entries':len(inputs),'bytes':a.out.stat().st_size}))
