"""Recreate the PK22 mode 12 bundle without PyTorch, NumPy or private sources."""
from pathlib import Path
import hashlib,struct,sys
D=Path(__file__).resolve().parent
def pack(common,p):
    if len(common)!=2936 or len(p)!=3672 or p[:8]!=b'PN22'+struct.pack('<I',1):
        raise ValueError('Expected the G1 decoder and common weights')
    # FP16 in input-major order, 12 rows x 24 controls, then 24 biases.
    w=p[736:]
    rows=w[-624:-48]
    kept=w[:-624]+b''.join(rows[i+12:i+16] for i in range(0,len(rows),48))+w[-36:-32]
    strike=b'PN22'+struct.pack('<I',4)+p[8:136]+kept
    return b'PK22'+struct.pack('<BI',12,len(common))+common+strike
if __name__=='__main__':
    source=Path(sys.argv[1]) if len(sys.argv)>1 else D/'weights/decoder-1500-2201-6.pn22'
    blob=pack((D/'weights/common.nh').read_bytes(),source.read_bytes())
    print('SHA256',hashlib.sha256(blob).hexdigest())
    if len(sys.argv)>2:
        with Path(sys.argv[2]).open('xb') as f:f.write(blob)
    if blob!=(D.parent/'assets/selected.nh').read_bytes():
        raise SystemExit('Different weights. Keep the candidate separate.')
    if blob[2945:]!=(D/'weights/strike.pn22').read_bytes():
        raise SystemExit('Strike mismatch')
    print('PASS 5445 bytes identical')

