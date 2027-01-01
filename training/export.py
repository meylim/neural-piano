from models import *
from pathlib import Path
import numpy as np,struct
data=np.load('dev/labels.npz')
for tag,k,b in [(1,'decoder',1500)]:
 for seed,mode in [(2201,6)]:
    stem=f'{k}-{b}-{seed}-{mode}'
    f=Event(k,b).cuda()
    f.load_state_dict(t.load('sweep2/'+stem+'.pt',weights_only=True,map_location='cpu'))
    with open('models/'+stem+'.pn22','xb')as w:
        w.write(b'PN22'+struct.pack('<I',tag))
        for field in ('mu','sd','basis'):w.write(data[field].astype('<f4').tobytes())
        for layer in [f.a,f.b]+([f.mid]if tag==1 else [])+[f.out]:
            for a in [layer.weight.T,layer.bias]:
                w.write(a.detach().cpu().numpy().astype('<f2').tobytes())
    with t.no_grad():
        t.backends.cuda.matmul.allow_tf32=False
        for p in f.parameters():p.copy_(p.half().float())
        pred=f(t.tensor(data['x'],device='cuda')).cpu().numpy()
        pred.tofile('dev/'+stem+'.pred')
