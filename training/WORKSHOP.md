# A student for the G38 controls

Use Python 3.13 with PyTorch 2.6.0 installed. The exercise only reads the G38 table supplied in this checkout. No network or audio downloads. CUDA is preferred if available. Use a new output directory each time.

~~~sh
python -B training/workshop.py run-a
python -B training/workshop.py run-b
~~~

The script decodes the Meta table, withholds velocities divisible by seven for every key, and fits a network with a one-hot key, one normalized velocity, 48 tanh units and 24 outputs. Scaling uses the training partition only. Inspect student.json and report.json. Output rows are rounded and clipped to byte range. The reloaded JSON must reproduce predictions exactly within the same run and the test mean absolute error must beat the global training mean per byte.

Two local RTX 3070 runs with PyTorch 2.6.0+cu124 gave **8.0772** mean absolute byte error against **58.0700** for the constant baseline on 1,584 withheld rows. 9,592 training rows, seed 1504, 400 Adam updates. The JSON digest was 4bf3c52a3d81e469bb96d474e5dddc576659411418e0cffcda1e9cacbbb160a7 in both runs. Other platforms may vary.

This measures interpolation of stored bytes on one instrument. It provides no evidence of acoustic fidelity or transfer to new pianos. The JSON is for the exercise only. Do not replace selected.nh or Meta-8.bin. [Original training boundaries](README.md)

### Français

Cet exercice apprend à approximer les commandes existantes d’un seul piano sur des vélocités réservées. Les poids exportés en JSON restent indépendants du moteur. L’entraînement historique depuis les captations brutes nécessite encore des entrées privées.
