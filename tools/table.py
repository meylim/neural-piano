"""Lossless G38 codec for 88 x 127 x 24 controls and 88 x 17 x 24 anchors."""
from pathlib import Path
import struct
N=88*127
def predict(anchors,i):
    v=i%127;t=v%8;p=24*(i//127*17+v//8)
    return bytes((anchors[p+j]*(8-t)+anchors[p+j+24]*t+4)//8 for j in range(24))
def unpack(raw):
    if raw[:4]!=b'G38\x08':raise ValueError('G38 stride 8')
    n=4+88*17*24;a=raw[4:n]
    ix=struct.unpack_from('<%dH'%(N+1),raw,n)
    d=raw[n+2*(N+1):]
    if ix[0] or ix[-1]*6!=len(d):raise ValueError('offsets')
    rows=bytearray()
    for i in range(N):
        size=ix[i+1]-ix[i]
        if size not in (0,1,2,4):raise ValueError('stride')
        b=d[ix[i]*6:ix[i+1]*6]
        if size==4:rows.extend(b);continue
        row=predict(a,i)
        if size==0:rows.extend(row);continue
        bits=size*2
        for j,y in enumerate(row):
            delta=((b[j*bits//8]>>(j*bits%8))&((1<<bits)-1))-(1<<(bits-1))
            rows.append((y+delta)&255)
    return a,bytes(rows)
def pack(anchors,rows):
    if len(anchors)!=88*17*24 or len(rows)!=N*24:raise ValueError('shape')
    ix=[0];data=bytearray()
    for i in range(N):
        row=rows[24*i:24*i+24];base=predict(anchors,i)
        delta=[x-y for x,y in zip(row,base)]
        if row!=base:
            for bits in (2,4):
                limit=1<<(bits-1)
                if -limit<=min(delta) and max(delta)<limit:
                    data.extend(sum((x+limit)<<(j*bits) for j,x in enumerate(delta)).to_bytes(3*bits,'little'))
                    break
            else:data.extend(row)
        ix.append(len(data)//6)
    return b'G38\x08'+anchors+struct.pack('<%dH'%(N+1),*ix)+data
if __name__=='__main__':
    raw=(Path(__file__).resolve().parents[1]/'assets/packed/Meta-8.bin').read_bytes()
    a,rows=unpack(raw);rebuilt=pack(a,rows)
    if unpack(rebuilt)!=(a,rows):raise ValueError('Control mismatch')
    print('11176 rows, equal controls. Byte identical:',raw==rebuilt)
