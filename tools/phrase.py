"""One synthetic note and a half pedal. All event times are in milliseconds."""
from pathlib import Path
import struct
events = [(0, 0, 60, 85), (180, 7, 64, 64), (440, 1, 60, 0), (950, 7, 64, 0)]
with Path("note.events").open("xb") as dst:
    for event in events:
        dst.write(struct.pack("<4I", *event))
