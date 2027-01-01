# Meta Piano · G1 model card

Version 1.0.0. Task: real-time piano synthesis from note, velocity and pedal events. This is a hybrid instrument. The model does not generate a complete waveform by itself.

|Component|Role|Bytes|
|---|---|---:|
|Meta.pn11|Acoustic data for the physical renderer|9,071,892|
|Meta-8.bin|G38 table of 88 × 127 strike controls|123,842|
|selected.nh|PK22, mode 12, 9-byte header plus two learned components|5,445|
|W-Meta.bin|K only, two spatial coefficients per key|352|
|Meta-time.bin|BT only, eight signed coefficients per key|704|

The common NH07 hybrid maps 24 inputs through 32 and 16 hidden units to eight residual controls. It occupies 2,936 bytes. The PN22 correction takes 16 standardized inputs, hidden layers of 22, 22 and 12 units and two selected outputs. Its 1,182 parameters and normalization metadata occupy 2,500 bytes. The historical correction targets early brightness in roughly the first 4–50 ms. The bank, controller state, cached strike parameters, modes and resonances determine the resulting sound. An unchanged neural model can produce different audio across engine versions.

**CX–36H** is the frozen reference. **K** uses per-key timing and a W stereo profile. **V39BT** uses its AL base and a bounded time-varying sustain correction on 63 Meta keys. No W profile is applied in BT. K versus BT is a system comparison, not a single-factor ablation. Neither is ranked above CX by human votes.

G38 uses 17 anchors per key and a stride of eight. Each row has 24 unsigned controls recovered from anchor interpolation and 0, 6, 12 or 24 residual bytes. Conversion to native controls uses (byte − 85) / 170. The table codec is provided in tools/table.py. Acoustic identification and table fitting from new recordings require separate calibration data. This kit ships a fitted instrument.

Training and selection are detailed in [the recipe](training/README.md). Historical timbre and touch metrics depend on known instruments. There is no independent listener preference estimate or validation of a latency target on physical MIDI hardware. Avoid conclusions about other instruments or playback platforms from these clips.

Artifact SHA-256 for selected.nh is 2a219ce48931191426976efba8f308316136e5293eb9d3d21e6fde91a5dfc088. See [distribution terms](RIGHTS.md).
