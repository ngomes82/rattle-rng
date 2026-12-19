"""Check the exact AnTT specifications consumed by the Rattle crate."""
import argparse
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
from reference import split


def vector_checks(src):
    """Require reduction of both specifications to every frozen integer."""
    with (ROOT / "tests/vectors.csv").open(encoding="ascii", newline="") as f:
        rows = list(csv.DictReader(f))
    if len(rows) != 78:
        raise ValueError("Expected the 78 version 0.1 replay vectors")
    with (src / "Vectors.antt").open("w", encoding="utf-8") as f:
        print("from RngMath.Spec use counter, mix32, mix64, noise32, noise64", file=f)
        print("from std.Path use refl, ◌≡◌", file=f)
        for i, row in enumerate(rows):
            for bits in (32, 64):
                p, s = int(row["position"]), int(row["seed"])
                word = int(row[f"u{bits}"])
                print(f"pub v{bits}_{i} : noise{bits} {p} {s} ≡ {word}", file=f)
                print(f"v{bits}_{i} = refl", file=f)
                _, step = split(s)
                child = int(row[f"split_u{bits}"])
                print(f"pub s{bits}_{i} : mix{bits} (counter {p} (noise64 0 {s}) {step}) ≡ {child}", file=f)
                print(f"s{bits}_{i} = refl", file=f)
    with (src / "Lib.antt").open("a", encoding="utf-8") as f:
        print("pub mod Vectors", file=f)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("antt_root", type=Path, help="the upstream antt directory containing lib/")
    parser.add_argument("--antt", default=os.environ.get("ANTT", "antt"), help="path to the antt binary")
    args = parser.parse_args()
    lib = args.antt_root.resolve() / "lib"
    if not (lib / "native" / "antt-project.json").is_file():
        parser.error(f"AnTT libraries missing under {lib}")
    with tempfile.TemporaryDirectory(prefix="rng-math-") as d:
        root = Path(d)
        src = root / "src"
        src.mkdir()
        (root / "antt-project.json").write_text(json.dumps({
            "name": "RngMath",
            "mounts": {"std": str(lib), "native": str(lib / "native")},
            "native-extensions": ["nat"],
        }), encoding="utf-8")
        shutil.copyfile(ROOT / "specs" / "Lib.antt", src / "Spec.antt")
        for file in (ROOT / "math").glob("*.antt"):
            shutil.copyfile(file, src / file.name)
        vector_checks(src)
        subprocess.run([args.antt, "check", "--no-cache", str(src)], check=True)
        print("AnTT accepted the standalone mathematics. Run Bazel for the implementation contracts.")


if __name__ == "__main__":
    main()
