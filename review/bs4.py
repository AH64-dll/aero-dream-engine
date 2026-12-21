"""Run the opt-in Cargo example on a genuine Broken Sky scene; not a player/development server."""
import argparse,pathlib,subprocess
p=argparse.ArgumentParser(description=__doc__);p.add_argument("output",type=pathlib.Path);a=p.parse_args()
root=pathlib.Path(__file__).resolve().parents[1];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
subprocess.run(["cargo","run","--locked","--offline","-p","aero-app","--features","pbr","--example","bs4-check","--",str(out)],cwd=root,check=True)
