# Training and export · selected branch

The training inputs are private. The shipped export can be reproduced without them, using Python 3.12 and the standard library from the repository root.

~~~text
python -B training/package.py
python -B tools/table.py
~~~

The first command reconstructs selected.nh from common.nh and the larger 24-output decoder, checks the compact strike block and compares the full result byte for byte. The second decodes 11,176 control rows and rebuilds G38 from the rows and original anchors. Neither operation trains a model.

## Reproducing the training steps with authorized inputs

Verified on a GeForce RTX 3070 with Python 3.13, PyTorch 2.6.0+cu124 and NumPy 2.4.4. The code targets CUDA. Start in an empty working directory and use absolute paths for SRC and the private inputs. Each arrow below is a separate reproducibility boundary.

1. Initial contact network. Input is a 48 kHz historical PNR7/PNX6 Meta bank, variant A. The 88 keys are split 58/10/10/10. Seed 10122026, AdamW, 1,700 steps and batches of 256. The script creates models/hybrid16.nh.
2. Common network. INPUT_BANKS holds one folder for each of Meta, Steinway, Kawai, Knight, Yamaha, KW, YDP and Salamander. Each report.json identifies a selected subdirectory with raw.pnr. The first six are training instruments. The YDP calibration error selects the checkpoint, Salamander is held for validation. The residual objective upweights small deviations from the physical prior. AdamW starts at 0.0015. Batch size 512, 4,000 steps. The historical selected step is 3,900. Compare refined/hybrid16.nh to weights/common.nh.
3. Strike decoder. PAIRS contains dev.npz and manifest.json. The G1 pairs comprise 1,556 rows ordered by instrument, split into 805 training, 601 validation and 150 development controls. The input array x has 16 features per row. Arrays y and target have 19,200 float samples per row, respectively the earlier frozen dry engine probe and its acoustic target. The manifest is a JSON array with split and instrument name in fields zero and one. Keep training rows first in the order above. Validation uses YDP and Salamander. Headroom is the last control. Iowa is excluded.
4. Labels use train-only standardization, onset alignment and short spectral and envelope measurements. The selected 1,468-parameter decoder (budget 1,500, seed 2201) fits 24 targets over 200 steps, then runs 240 audio-domain updates in mode 6. The loss approximates the frozen probe, ignores the limiter and fixes alignment. The export retains normalization and outputs 6 and 7. These 1,182 parameters implement the early correction. The selected run is reproduced here, not the historical architecture search.

~~~text
python -B SRC/training/initial.py META_A/raw.pnr models
python -B SRC/training/refine.py INPUT_BANKS refined
python -B SRC/training/replay.py PAIRS new-run
~~~

The replay script validates its output against the shipped reference and uses the frozen common weights during packaging. A different training run can correctly produce different weights. Preserve that output separately. CUDA drivers, floating-point implementations and versions may change the result. Do not load untrusted checkpoints.

|Verified artifact|SHA-256|
|---|---|
|Initial hybrid16|7cca42f469b17a6ec78afd857a2aba76a4c11b47f7d2e29ad84fdb4a224a0da1|
|Refined common|7fffd6a0892e239408420e2611e1584a5ece6835982d01479705a2d74672ba8b|
|Selected PK22|2a219ce48931191426976efba8f308316136e5293eb9d3d21e6fde91a5dfc088|

## Boundary of the release

The private source recordings, PNR extraction tools, dry V21 probe generator, raw training arrays and complete historical search are outside the package. This recipe reproduces training from prepared inputs. It does not claim that a third party can regenerate the instrument from raw WAV files using this archive alone. New instruments require their own fitted bank, control rows and optional profiles.
