"""Event networks. Same inputs and 24 labels per network. GRU runs two substeps, no note history."""
import torch as t
from torch import nn
L=nn.Linear
families=['mlp','res','film','gru','experts','physical','hybrid','decoder']
def width(k,b):
    def n(h):
        if k=='gru':return 3*(18+h)*h+(h+1)*24
        if k=='experts':return 3*(17*h+(h+1)*24)
        if k=='film':return 17*h+9*2*h+(h+1)*h+(h+1)*24
        if k=='physical':return 17*h+(h+1)*h+(h+1)*8+9*24
        if k=='decoder':return 17*h+(h+1)*h+(h+1)*12+13*24
        return 17*h+(h+1)*h+(h+1)*24
    return min(range(2,2049),key=lambda h:abs(n(h)-b))
class Event(nn.Module):
    def __init__(self,k,b):
        super().__init__();self.k=k;h=width(k,b);self.h=h
        if k=='experts':self.ex=nn.ModuleList(nn.Sequential(L(16,h),nn.Tanh(),L(h,24)) for i in range(3));return
        if k=='gru':self.cell=nn.GRUCell(16,h);self.out=L(h,24);return
        self.a=L(16,h);self.b=L(h,h)
        if k=='film':self.c=L(8,2*h)
        if k in ['physical','decoder']:
            z=8 if k=='physical' else 12
            self.mid=L(h,z);self.out=L(z,24)
        else:self.out=L(h,24)
    def forward(self,x):
        k=self.k
        if k=='experts':
            w=t.stack([(-x[:,0]-.2).clamp(0,1),(x[:,0]-.2).clamp(0,1)],1)
            w=t.stack([w[:,0],1-w.sum(1),w[:,1]],1)
            return (t.stack([f(x) for f in self.ex],1)*w[:,:,None]).sum(1).tanh()
        if k=='gru':
            h=self.cell(t.cat([x[:,:1],x[:,1:2]*0,x[:,2:]],1))
            return self.out(self.cell(x,h)).tanh()
        h=self.a(x).tanh()
        z=self.b(h)
        if k=='res':z=z+h
        if k=='film':
            gain,bias=self.c(x[:,8:]).chunk(2,1)
            z=z*(1+.5*gain.tanh())+bias
        z=z.tanh()
        if k=='physical':
            # Constrain the first two outputs to a two-timescale decaying pulse.
            p=self.mid(z).tanh()
            q=self.out(p)
            a=p[:,:1];d=t.sigmoid(p[:,1:2]*3)
            return t.cat([a,a*d,q[:,2:].tanh()],1)
        if k=='decoder':z=self.mid(z).tanh()
        q=self.out(z)
        if k=='hybrid':
            # Fixed prior of a short positive strike and speed-dependent tail.
            v=t.sigmoid(x[:,1:2])
            a=.24+.08*v
            q=t.cat([q[:,:1]+a,q[:,1:2]+a*(.28-.12*v),q[:,2:]],1)
        return q.tanh()

