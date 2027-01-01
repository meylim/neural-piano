"""Event hammer experiments, only previously derived parameters. No MIDI training."""
from pathlib import Path
import torch as T, numpy as np,sys,json,struct,hashlib
from torch import nn
root=Path(sys.argv[1]);out=Path(sys.argv[2]);out.mkdir(exist_ok=True)
seed=10122026
T.manual_seed(seed);np.random.seed(seed)
dev='cuda'
T.backends.cuda.matmul.allow_tf32=False
print(T.cuda.get_device_name(),flush=True)
names='Meta Steinway Kawai Knight Yamaha KW YDP Salamander'.split()
(out/'split.json').write_text(json.dumps(dict(train=names[:6],calibration=names[6],validation=names[7])))
def features_of(name):
 folder=root/name
 raw=folder/json.loads((folder/'report.json').read_text())['selected']/'raw.pnr'
 b=raw.read_bytes()
 e=b[9353852:];b=b[:9353852]
 assert b[:4]==b'PNR7' and e[:4]==b'PNX6'
 # Derived adjacent-layer descriptors from the bank, one row per key and recorded layer.
 i=732;r=8979068+164640;u=4;rows=[]
 for m in range(21,109):
  k,=struct.unpack_from('<i',b,i)
  hz=np.frombuffer(b,'<f4',k,i+4)
  i+=40+4*k
  grid=np.frombuffer(b,'<f2',5*149*(2*k+6),i).reshape(5,149,-1)
  i+=grid.nbytes
  rr=np.frombuffer(e,'<f4',10,u).reshape(2,5).T
  u+=40+(3390 if m<=64 else 0)
  take=np.frombuffer(b,'<f2',5*4*k,r+4*k).reshape(5,4,k).astype('f')
  r+=44*k
  # Separate low-mode predictors and higher-mode targets.
  first=take[:,:,:4].mean(2)
  rest=take[:,:,4:]
  late=rest[:,2].mean(1)/6
  spread=rest[:,1].std(1)/3.142
  residual=rest[:,0].mean(1)/6
  hi=take[:,0,hz>=3000].mean(1)/6 if np.any(hz>=3000) else residual
  rows.append(np.c_[rr[:,0]/3,rr[:,1],first[:,0]/6,first[:,1]/np.pi,first[:,2]/6,first[:,3]/np.pi,residual,late,spread,hi])
 assert r==len(b)-89408
 return T.tensor(np.array(rows),device=dev,dtype=T.float32)
features=T.stack([features_of(n)for n in names])
def generate(ids,n):
  # Context trajectories are simulated, not measured sequences.
  ix=T.randint(88,(n,),device=dev)
  ins=T.tensor(ids,device=dev)[T.randint(len(ids),(n,),device=dev)]
  pitch=ix.float()/87
  prev=T.rand(n,device=dev);history=T.zeros_like(prev);pedal=T.rand_like(prev)
  xs=[];ys=[];phys=[]
  for t in range(4):
    a=T.rand(13,n,device=dev)
    vel=(prev+(a[0]-.5)*.5).clamp(.05,1)
    if t==0:vel=a[0]
    z=((vel-.14)/.19).clamp(0,4)
    j=z.long().clamp_max(3)
    w=(z-j).unsqueeze(1)
    rr,corr,low,phase,decay,end,res,late,spread,hi=T.lerp(features[ins,ix,j],features[ins,ix,j+1],w).T
    recent=(1-a[1]**2) if t else a[1]*0
    history=.6*history+.4*recent
    pedal=(.7*pedal+.3*a[2])
    held=(a[3]>.65).float()*recent
    damp=1-T.maximum(held,pedal)
    energy=recent*prev*(1-damp*a[4])
    angle=6.283185*a[5];re=energy*T.cos(angle);im=energy*T.sin(angle)
    hammer=recent**4
    sym=(a[6]*2-1)*pedal
    soft=a[7]*(a[8]>.65);sost=(a[9]>.9).float()
    l1=a[10]*2-1;l2=a[11]*2-1
    x=T.stack([pitch,vel,prev,recent,history,energy,re,im,hammer,damp,pedal,sym,sost,soft,rr,corr,low,phase,decay,end,l1,l2,vel-prev,held],1)
    # Bounded physical prior: opposing string speed increases impact,
    # less recovery reduces brightness. No paired live collision labels.
    mech=.34*im-.22*hammer+.08*sym+.10*re*vel
    base=T.stack([mech,mech*.5-.25*soft,.24*re,-.3*mech+.2*soft,
        .12*(1.-vel)-.13*pitch-.16*im,.25*mech-.20*soft,.2*sym+.1*sost*energy,.18*re-.12*im],1)
    # Adjacent layers are a proxy. No independent repeated recordings.
    c=(1.-corr).clamp(0,2)
    variation=T.stack([.76*l1*rr,.55*l1*(hi-res)+.12*l2*spread,
        .55*l1*phase+.20*l2*spread,-.3*l1*(late-res)+.1*l2*low,
        .23*l1*(phase-end)+.10*l2*c,.54*l1*hi+.12*l2*spread,
        .38*l1*(res-late)+.16*l2*spread,.45*l1*(low-res)+.18*l2*c],1)
    interaction=T.stack([.12*re*history,.16*im*vel,.24*im*history,.1*damp*energy,.07*sym*recent,
       .12*energy*(1-soft),.14*re*pedal,.15*mech*c],1)
    xs.append(x);ys.append((base+variation+interaction).clamp(-1,1));phys.append(base)
    prev=vel
  return T.stack(xs),T.stack(ys),T.stack(phys)
samples={'train':generate(list(range(6)),32768),'YDP':generate([6],4096),'Salamander':generate([7],4096)}
class Net(nn.Module):
 def __init__(self,mode):
    super().__init__();self.mode=mode
    self.net=nn.Sequential(nn.Linear(32 if mode=='recurrent' else 24,32),nn.Tanh(),nn.Linear(32,16),nn.Tanh(),nn.Linear(16,8),nn.Tanh())
 def forward(self,x,b):
    if self.mode=='recurrent':
        h=T.zeros_like(b[0]);y=[]
        for a in x:
            h=self.net(T.cat([a,h],-1));y.append(h)
        return T.stack(y)
    if self.mode=='conditional':
        x=x.clone();x[:,:,20:22]=0
    q=self.net(x)
    return (q+b).clamp(-1,1) if self.mode=='hybrid' else q
def score(pred,y):return round(float((pred-y).square().mean().sqrt()),7)
scores={}
def export(net,mode,precision):
    raw=bytearray(b'NH07'+bytes([['conditional','recurrent','latent','hybrid'].index(mode),precision,0,0]))
    q=Net(mode).to(dev)
    with T.no_grad():
        for i,(orig,p) in enumerate(zip(net.parameters(),q.parameters())):
            x=orig.detach().cpu().numpy()
            if i%2==0:x=x.T.copy()
            if precision==8:
                scale=float(np.max(abs(x))/127)
                val=np.rint(x/scale).clip(-127,127).astype('i1')
                raw+=struct.pack('<f',scale)+val.tobytes()
                y=val.astype('f')*scale
            else:
                y=x.astype('<f2' if precision==16 else '<f4');raw+=y.tobytes()
            p.copy_(T.tensor(y.T.copy() if i%2==0 else y,device=dev))
    (out/f'{mode}{precision}.nh').write_bytes(raw)
    return q,len(raw)

old=Net('hybrid').to(dev)
buf=Path('models/hybrid16.nh').read_bytes()
with T.no_grad():
 i=8
 for p in old.parameters():
    val=np.frombuffer(buf,'<f2',p.numel(),i).reshape(tuple(reversed(p.shape))).T
    p.copy_(T.tensor(val.copy(),device=dev));i+=val.nbytes
 assert i==len(buf)
net=Net('hybrid').to(dev);net.load_state_dict(old.state_dict());o=T.optim.AdamW(net.parameters(),lr=.0015)
best=1
for step in range(4000):
 ix=T.randint(32768,(512,),device=dev)
 x,y,b=[t[:,ix] for t in samples['train']]
 loss=((net(x,b)-y).square()/(.004+(y-b).abs())).mean()
 o.zero_grad(set_to_none=True);loss.backward();o.step()
 if step in [2200,3250,3700]:o.param_groups[0]['lr']*=.35
 if step%100==99:
    with T.no_grad():
        x,y,b=samples['YDP']
        err=score(net(x,b),y)
        if err<best:
            best=err;beststep=step+1;q,n=export(net,'hybrid',16)
for name,(x,y,b)in samples.items():
 with T.no_grad():scores[name]=dict(physics=score(b,y),old=score(old(x,b),y),common=score(q(x,b),y),step=beststep)
print(scores)
(out/'scores.json').write_text(json.dumps(scores,indent=2))
