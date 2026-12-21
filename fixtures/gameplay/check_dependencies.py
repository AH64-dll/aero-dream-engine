"""Clean D consumer of real K1/K2/K5/K6 crates. Call from workspace root."""
from pathlib import Path
import tempfile,subprocess
root=Path.cwd()
with tempfile.TemporaryDirectory() as tmp:
 p=Path(tmp);(p/'src').mkdir();(p/'src/main.rs').write_bytes((root/'fixtures/gameplay/check_dependencies.rs').read_bytes())
 manifest='[workspace]\n[package]\nname="d_consumer"\nversion="0.0.0"\nedition="2021"\n[dependencies]\n'
 for name,folder in [('aero-content','content'),('aero-simulation','simulation'),('aero-kernel','kernel'),('aero-contracts','contracts'),('aero-verification','verification'),('aero-dev','dev')]:manifest+=f'{name}={{path="{root/folder}"}}\n'
 (p/'Cargo.toml').write_text(manifest);subprocess.run(['cargo','run','--offline','--manifest-path',str(p/'Cargo.toml')],check=True)
