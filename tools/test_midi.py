"""RC1 adaptation. Self-contained fixtures replace private musical studies."""
import struct, unittest
from midi import events

def smf(*tracks):
    return b'MThd'+struct.pack('>IHHH',6,int(len(tracks)>1),len(tracks),96)+b''.join(
        b'MTrk'+struct.pack('>I',len(t))+t for t in tracks)

class Test(unittest.TestCase):
    def test_pedal(self):
        blob=smf(b'\0\x90\x3c\x48\x60\x3c\0\x60\xb0\x40\x37\0\xff\x2f\0')
        self.assertEqual(list(events(blob)),[(0,0,60,72),(500,1,60,0),(1000,7,64,55)])
    def test_multitrack(self):
        blob=smf(b'\x60\xff\x51\x03\x03\xd0\x90\0\xff\x2f\0',b'\0\x90\x3c\x48\x60\x3c\0\x60\xb0\x40\x37\0\xff\x2f\0')
        self.assertEqual(list(events(blob)),[(0,0,60,72),(500,1,60,0),(750,7,64,55)])
    def test_invalid(self):
        for blob in (b'',smf(b'\0\x90\x04\x32\0\xff\x2f\0'),smf(b'\0\x90\x3c\x48')[:-1]):
            with self.assertRaises(ValueError):list(events(blob))
if __name__=='__main__':unittest.main()
