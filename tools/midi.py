"""Convert piano-only SMF 0/1 PPQ to the G1 event stream. No external dependencies."""
from pathlib import Path
import struct,sys
def events(blob):
    if blob[:4]!=b'MThd':raise ValueError('Missing MThd')
    size,fmt,count,ppq=struct.unpack_from('>IHHH',blob,4)
    if size!=6 or fmt not in (0,1) or not 1<=ppq<=32767 or not 1<=count<=256 or (fmt==0 and count!=1):
        raise ValueError('Expected SMF 0/1, PPQ timing')
    pos=14
    def take(n):
        nonlocal pos
        if pos+n>limit:raise ValueError('Truncated MIDI')
        a=pos;pos+=n
        return blob[a:pos]
    def var():
        x=0
        for _ in range(4):
            c=take(1)[0];x=(x<<7)|(c&127)
            if c<128:return x
        raise ValueError('Invalid VLQ')
    timeline=[]
    for track in range(count):
        limit=len(blob)
        if take(4)!=b'MTrk':raise ValueError('Missing track')
        n=int.from_bytes(take(4),'big');limit=pos+n
        if limit>len(blob):raise ValueError('Short track')
        tick=0;last=0
        while pos<limit:
            tick+=var();s=take(1)[0]
            if s==255:
                last=0;k=take(1)[0];payload=take(var())
                if k==81:
                    if len(payload)!=3 or not any(payload):raise ValueError('Tempo')
                    timeline.append((tick,-1,int.from_bytes(payload,'big'),0))
                if k==47:pos=limit
                continue
            if s in (240,247):last=0;take(var());continue
            if s<128:
                if not last:raise ValueError('Running status')
                pos-=1;s=last
            if not 128<=s<240:raise ValueError('MIDI status')
            last=s;kind=s>>4
            data=take(1 if kind in (12,13) else 2)
            if max(data)>127:raise ValueError('MIDI data')
            if kind not in (8,9,11):continue
            m,v=data
            if kind==11:
                if m not in (64,66,67,120,123):continue
                k=7
            else:
                if not 21<=m<=108:raise ValueError('Outside piano range 21–108')
                k=int(kind==8 or v==0)
            timeline.append((tick,k,m,v))
            if len(timeline)>1000000:raise ValueError('Too many events')
    clock=old=0;tempo=500000
    for tick,k,m,v in sorted(timeline,key=lambda e:e[0]):
        clock+=(tick-old)*tempo;old=tick
        if k<0:tempo=m;continue
        ms=(clock+500*ppq)//(1000*ppq)
        if ms>3600000:raise ValueError('Over one hour')
        yield ms,k,m,v
def convert(src,dst):
    if src.stat().st_size>8_000_000:raise ValueError('Over 8 MB')
    raw=b''.join(struct.pack('<4I',*row) for row in events(src.read_bytes()))
    if not raw:raise ValueError('No piano events')
    with dst.open('xb') as f:f.write(raw)
if __name__=='__main__':
    if len(sys.argv)!=3:raise SystemExit('midi.py INPUT.mid OUTPUT.events')
    convert(Path(sys.argv[1]),Path(sys.argv[2]))
