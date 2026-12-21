"""Build B's independent consumer of production game APIs without adding engine crate dependency cycles."""
import pathlib,sys,tempfile,shutil,subprocess,os
root=pathlib.Path(__file__).resolve().parents[2];out=pathlib.Path(sys.argv[1]).absolute();out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix='b-held-review-') as temp:
 p=pathlib.Path(temp);(p/'src').mkdir()
 shutil.copyfile(root/'cooker/held-review/main.rs',p/'src/main.rs')
 deps={'aero-app':('app',['pbr']),'aero-content':('content',[]),'aero-presentation':('presentation',['pbr']),'aero-simulation':('simulation',[])}
 lines=['[package]','name="b-held-review"','version="0.0.0"','edition="2021"','[workspace]','[dependencies]']
 for name,(path,features) in deps.items():lines.append(f'{name}={{path="{root/path}",features='+str(features).replace("'",'"')+'}')
 (p/'Cargo.toml').write_text('\n'.join(lines)+'\n');env={**os.environ,'CARGO_TARGET_DIR':str(root/'target')}
 subprocess.run(['cargo','run','--offline','--manifest-path',str(p/'Cargo.toml'),'--',str(out)],env=env,check=True)
