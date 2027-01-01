from models import *
from pathlib import Path
import numpy as np,json,csv,sys,time
D=Path.cwd()
import os
DATA=Path(os.environ.get('PIANO_DATA','dev'))
t.backends.cuda.matmul.allow_tf32=False
out=D/sys.argv[1];out.mkdir()
rows=json.loads((DATA/'manifest.json').read_text())
data=np.load(D/'dev/labels.npz')
x,y=[t.tensor(data[k],device='cuda') for k in ('x','y')]
groups={n:t.tensor([r[1]==n for r in rows],device='cuda')for n in dict.fromkeys(r[1] for r in rows)}
nt=sum(1 for r in rows if r[0]=='train')
assert all(r[0]=='train' for r in rows[:nt])
weights=t.tensor([3,2,1,1,.6,.4,1.5,1.5,1,1,.7,.7,.7,.7,.25,.25,.25,.35,1,1,.7,.5,.5,.5],device='cuda')
def loss(p,y):return (((p-y).square()+.0036).sqrt()-.06).mul(weights).mean(-1)
w=t.tensor([1/sum(r[1]==n for r in rows) for _,n,*_ in rows[:nt]],device='cuda')
w=w/w.mean()
a,b=x[:nt],y[:nt]
def scores(pred):
    ls=loss(pred,y)
    return t.stack([(ls[:nt]*w).mean(),*(ls[mask].mean()for mask in groups.values())]).tolist()
print(t.cuda.get_device_name(),nt,flush=True)
start=time.monotonic()
with (out/'scores.csv').open('x',newline='')as f,(out/'history.csv').open('x',newline='')as g:
    z=csv.writer(f);hist=csv.writer(g)
    header=['family','target','params','width','seed','step','train',*groups]
    z.writerow(header);hist.writerow(header)
    for k,p in [('zero',t.zeros_like(y)),('median',b.median(0).values.expand_as(y)),('mean',(b*w[:,None]).mean(0).expand_as(y))]:
        z.writerow([k,0,0,0,0,0,*scores(p)])
    for seed in [2201]:
        for budget in [1500]:
            for kind in ['decoder']:
                t.manual_seed(seed)
                model=Event(kind,budget).cuda()
                opt=t.optim.AdamW(model.parameters(),lr=.004,weight_decay=.01,fused=True)
                count=sum(m.numel()for m in model.parameters())
                prefix=[kind,budget,count,model.h,seed]
                best=float('inf')
                for i in range(1,201):
                    opt.zero_grad(set_to_none=True)
                    l=(loss(model(a),b)*w).mean()
                    l.backward();opt.step()
                    if i in (1,5,10,20,40,60,80,100,150,200):
                        with t.no_grad():s=scores(model(x))
                        hist.writerow([*prefix,i,*s])
                        val=(s[7]+s[8])*.5
                        if val<best:
                            best=val;line=[*prefix,i,*s]
                            state={k:v.detach().clone() for k,v in model.state_dict().items()}
                z.writerow(line);f.flush();g.flush()
                t.save({k:v.cpu() for k,v in state.items()},out/f'{kind}-{budget}-{seed}.pt')
            print(seed,budget,round(time.monotonic()-start,1),flush=True)

