"""Replay selected CUDA branch from trusted private training pairs in a fresh directory."""
from pathlib import Path
import os,sys,subprocess
here=Path(__file__).resolve().parent
if len(sys.argv)!=3:raise SystemExit('replay.py INPUT_DIRECTORY NEW_RUN_DIRECTORY')
src,run=[Path(a).resolve() for a in sys.argv[1:]]
for n in ('dev.npz','manifest.json'):
    if not (src/n).is_file():raise SystemExit('Missing '+n)
run.mkdir()
for name in ['dev','models']:(run/name).mkdir()
env=dict(os.environ,PIANO_DATA=str(src))
for cmd in [['labels.py'],['train.py','sweep1'],['direct.py','sweep2'],['export.py'],['package.py','models/decoder-1500-2201-6.pn22','candidate.nh']]:
    subprocess.run([sys.executable,'-B',here/cmd[0],*cmd[1:]],cwd=run,env=env,check=True)

