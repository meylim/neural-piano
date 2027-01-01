"""Event targets measured relative to the frozen V21 contact. No raw MIDI performance input."""
from pathlib import Path
import torch as t,numpy as np,json
D=Path.cwd()
import os
DATA=Path(os.environ.get('PIANO_DATA','dev'))
t.backends.cuda.matmul.allow_tf32=False
def prepare():
    rows=json.loads((DATA/'manifest.json').read_text())
    data=np.load(DATA/'dev.npz')
    to=lambda a:t.as_tensor(a,device='cuda',dtype=t.float32)
    train=t.tensor([r[0]=='train' for r in rows],device='cuda')
    x=to(data['x']);mu=x[train].mean(0);sd=x[train].std(0).clamp_min(.0001)
    x=((x-mu)/sd).clamp(-4,4)
    a=t.stack([to(data['target']),to(data['y'])],1)
    a=a/a.square().mean(-1,True).sqrt().clamp_min(1e-6)
    p=a[:,:,:9600].reshape(len(a),2,-1,24).square().mean(-1)
    p=p/p.amax(-1,True).clamp_min(1e-8)
    onset=((p[:,:,:-1]+p[:,:,1:])>.002).long().argmax(-1)*24
    b=a.gather(2,onset[:,:,None]+t.arange(4800,device='cuda'))
    def delta(z,gain=1):return ((z[:,0]-z[:,1])*gain).clamp(-1,1)
    mag=lambda z:(z.square().mean(-1)+1e-6).log()*.5
    starts=[0,96,240,480,960,2400,4800]
    seg=[b[:,:,l:h]for l,h in zip(starts,starts[1:])]
    amp=[delta(mag(s),1.25)for s in seg]
    tone=[delta(mag(s.diff(dim=-1))-mag(s),1.5) for s in seg[:4]]
    f0=to([440*2**((r[2]-69)/12)for r in rows])
    phase=-2*np.pi*f0[:,None]*t.arange(2400,device='cuda')/48000
    harmonics=[]
    win=t.hann_window(2400,device='cuda')
    for j in range(1,5):
        h=(b[:,:,:2400]*t.polar(win.expand_as(phase),j*phase)[:,None]).sum(-1)/1200
        harmonics.append(h)
    h=t.stack(harmonics,-1)
    amps=delta((h.abs()+.015).log())
    angle=t.angle(h[:,:,1:]*h[:,:,0,None].conj()**t.arange(2,5,device='cuda'))
    rel=t.sin(angle[:,0]-angle[:,1])*(h.abs().amin(1)[:,1:]*10).clamp_max(1)
    rel*=((f0*.05>=4)&(f0<5000))[:,None]
    # Time proxy only. Timing includes microphone and propagation.
    rise=(p>.8).int().argmax(-1)*.5-onset/48
    timing=delta(rise,.1)
    # Learned basis of the relative RMS envelope, not raw waveform phase.
    shape=delta(mag(b[:,:,:2400].reshape(len(b),2,25,96)),1.0)
    _,_,basis=t.linalg.svd(shape[train],full_matrices=False)
    basis=basis[:6]
    coeff=(shape@basis.T/2).clamp(-1,1)
    y=t.cat([t.stack(amp+tone,1),amps,rel,timing[:,None],coeff],1)
    assert y.shape==(len(rows),24) and t.isfinite(y).all() and t.isfinite(x).all()
    return x,y,rows,mu,sd,basis,shape
if __name__=='__main__':
    x,y,r,m,s,b,a=prepare()
    print(t.cuda.get_device_name(),x.shape,y.shape)
    for name in dict.fromkeys(u[1] for u in r):
        k=t.tensor([u[1]==name for u in r],device='cuda')
        print(name,y[k,:6].median(0).values.tolist(),float((a[k]-2*y[k,18:]@b).abs().mean()))
    np.savez(D/'dev/labels.npz',**{k:v.cpu().numpy()for k,v in dict(x=x,y=y,mu=m,sd=s,basis=b,shape=a).items()})
