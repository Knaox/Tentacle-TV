# Résume les lignes `video-params` / `video-target-params` d'un journal de banc (les champs qui comptent).
import json, sys
KEYS = ("pixelformat", "hw-pixelformat", "w", "h", "primaries", "gamma", "sig-peak", "colormatrix", "max-luma", "min-luma")
for line in open(sys.argv[1], encoding="utf-8"):
    for key in ("video-params", "video-target-params"):
        if line.startswith(f"fait   {key} = "):
            value = json.loads(line.split(" = ", 1)[1])
            print(key, {k: value.get(k) for k in KEYS if k in value})
