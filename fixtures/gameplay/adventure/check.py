"""Offline original standalone Adventure smoke, normal inputs only."""
import subprocess,sys
subprocess.run(["cargo","run","--offline","--locked","-p","aero-simulation","--example","adventure-smoke","--",sys.argv[1]],check=True)
