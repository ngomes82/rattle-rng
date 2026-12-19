"""Build Linux statistical test adapters using the actual SplitMix32 kernel."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from check import ROOT, build_library

SOURCES = ROOT / "tests/stats"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="directory for feed32 and optionally testu01")
    parser.add_argument("--testu01", type=Path, help="TestU01 1.2.3 source install prefix")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rng-stats-") as directory:
        tmp = Path(directory)
        rustc, link = build_library(tmp)
        subprocess.run([*rustc, SOURCES / "feed.rs", *link, "-o", args.out / "feed32"], check=True)
        if args.testu01:
            bridge = tmp / "bridge.a"
            subprocess.run([*rustc, "--crate-type=staticlib", SOURCES / "bridge.rs",
                            *link, "-o", bridge], check=True)
            libs = args.testu01 / "lib"
            subprocess.run([os.environ.get("CC", "cc"), "-O3", "-I", args.testu01 / "include",
                            SOURCES / "testu01.c", bridge, libs / "libtestu01.a",
                            libs / "libprobdist.a", libs / "libmylib.a", "-lm", "-ldl",
                            "-pthread", "-o", args.out / "testu01"], check=True)


if __name__ == "__main__":
    main()
