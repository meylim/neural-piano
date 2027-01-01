"""Direct differentiable correction of a frozen acoustic probe, validated again in Rust.
Approximations: side cancels in mono, fixed alignment, limiter ignored. [DDSPP] [EXC-22]"""
from models import *
from pathlib import Path
import numpy as np,json,csv,sys
D=Path.cwd()
import os
DATA=Path(os.environ.get('PIANO_DATA','dev'))
t.backends.cuda.matmul.allow_tf32=False
device='cuda'
def gpu(a):return t.as_tensor(a,device=device,dtype=t.float32)
meta=json.loads((DATA/'manifest.json').read_text())
d=np.load(DATA/'dev.npz');lab=np.load('dev/labels.npz')
x=gpu(lab['x']);y=gpu(lab['y']);basis=gpu(lab['basis'])
ids={n:t.tensor([i for i,r in enumerate(meta)if r[1]==n],device=device) for n in dict.fromkeys(r[1] for r in meta)}
train=[ids[n]for n in list(ids)[:6]]
valid=t.cat([ids['YDP'],ids['Salamander']])
def norm(a):
 a=gpu(a);s=a.square().mean(1,True).sqrt().clamp_min(1e-6)
 p=a[:,:9600].reshape(len(a),-1,24).square().mean(2)
 j=((p[:,:-1]+p[:,1:])>p.amax(1,True)*.002).int().argmax(1)*24
 return a/s,j
actual,onset=norm(d['y']);ref,offset=norm(d['target'])
time=t.arange(2400,device=device)
taper=((25-t.arange(25,device=device))/8).clamp_max(1)
slope=time//96
mix=(time%96)/96
def align(a,shift):return a.gather(1,shift[:,None]+time)
def warp(idx,q,mode):
 z=actual[idx,:2400]
 if mode&2:
    env=(q[:,18:]@basis)*2
 else:
    env=q[:,[0,1,2,2,2]+[3]*5+[4]*15]*.8
 knots=t.nn.functional.pad((.65*env.clamp(-.55,.65)*taper).exp(),(0,1),value=1.)
 gain=knots[:,slope]+mix*(knots[:,slope+1]-knots[:,slope])
 tilt=(.35*q[:,6:7]+.20*q[:,7:8])*(1-time/2400)
 if mode&4:z=z+tilt*(z-t.nn.functional.pad(z[:,:-1],(1,0)))
 sig=t.cat([z*gain,actual[idx,2400:12000]],1)
 return align(sig,onset[idx])
cuts=[0,96,240,480,960,2400]
windows=[]
for l,h in zip(cuts,cuts[1:]):
 n=h-l;freq=t.arange(1+n//2,device=device)*48000/n
 windows.append((l,h,t.hann_window(n,device=device),freq,(freq>=4000).float()))
def descriptor(a):
 out=[]
 for l,h,w,f,mask in windows:
    z=a[:,l:h];p=t.fft.rfft(z*w).abs().square()
    p=p/p.sum(1,True).clamp_min(1e-7)
    amp=.5*(z.square().mean(1)+1e-6).log()
    hf=.5*((p*mask).sum(1)+1e-8).log()
    center=((p*f).sum(1)+100).log()
    out.append(t.stack([amp,hf,center],1))
 return t.stack(out,1)
target=descriptor(align(ref,offset))
weights=gpu([[1.2,.35,1.3],[1.,.35,1.3],[.85,.35,1.3],[.7,.35,1.3],[.5,.35,1.3]])
def errors(sig,idx):
 u=descriptor(sig)-target[idx]
 return (((u*u+0.0025).sqrt()-.05)*weights).mean((1,2))
base=errors(align(actual,onset),t.arange(len(meta),device=device))
def losses(model,idx,mode):
 q=model(x[idx]);cost=errors(warp(idx,q,mode),idx)
 # penalise individual regressions. Retain the modal auxiliary tasks.
 reg=(q[:,10:18]-y[idx,10:18]).square().mean(1)*.01
 return cost+0.55*(cost-base[idx]).relu()+reg+.003*q.square().mean(1)
if __name__=='__main__':
    out=Path(sys.argv[1]);out.mkdir()
    with (out/'history.csv').open('x',newline='')as f:
        w=csv.writer(f);w.writerow(['stem','step','train','YDP','Salamander','average'])
        for seed in [2201]:
            for family,budget in [('decoder',1500)]:
                for mode in [6]:
                    t.manual_seed(seed)
                    stem=f'{family}-{budget}-{seed}'
                    model=Event(family,budget).cuda()
                    model.load_state_dict(t.load('sweep1/'+stem+'.pt',weights_only=True,map_location='cpu'))
                    opt=t.optim.AdamW(model.parameters(),lr=.0009,weight_decay=.02,fused=True)
                    best=1e9
                    for i in range(241):
                        idx=t.cat([a[t.randint(len(a),(24,),device=device)]for a in train])
                        opt.zero_grad(set_to_none=True)
                        l=losses(model,idx,mode).mean()
                        if i%20==0:
                            with t.no_grad():
                                values=[float(losses(model,ids[n],mode).mean())for n in ['YDP','Salamander']]
                            val=sum(values)*.5
                            w.writerow([stem+'-'+str(mode),i,float(l.detach()),*values,val]);f.flush()
                            if val<best:
                                best=val;step=i;state={k:v.detach().clone()for k,v in model.state_dict().items()}
                        if i<240:l.backward();opt.step()
                    print(stem,mode,step,best,flush=True)
                    t.save({k:v.cpu() for k,v in state.items()},out/(stem+'-'+str(mode)+'.pt'))
