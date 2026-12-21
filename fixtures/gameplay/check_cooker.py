from pathlib import Path
import tempfile,subprocess
root=Path.cwd()
with tempfile.TemporaryDirectory() as tmp:
 p=Path(tmp);(p/'src').mkdir();(p/'src/main.rs').write_bytes((root/'fixtures/gameplay/content_cook_peer.rs').read_bytes());(p/'cache').mkdir()
 (p/'Cargo.toml').write_text('[workspace]\n[package]\nname="d-cooker-peer"\nversion="0.0.0"\nedition="2021"\n[dependencies]\n'+''.join(f'{n}={{path="{root/k}"}}\n' for n,k in [('aero-simulation','simulation'),('aero-content','content')]))
 subprocess.run(['cargo','run','--offline','--manifest-path',str(p/'Cargo.toml'),'--',str(p/'cache')],check=True)
