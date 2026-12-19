"""Check the reference vectors, optionally running a native or Rattle replay."""
import argparse
import difflib
import filecmp
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
from reference import FIXTURE, trace


def compare(name, actual, expected):
    if actual != expected:
        delta = difflib.unified_diff(
            expected.decode("ascii").splitlines(keepends=True),
            actual.decode("ascii", errors="replace").splitlines(keepends=True),
            fromfile="vectors.csv", tofile=name,
        )
        sys.stderr.writelines(list(delta)[:35])
        raise SystemExit(f"{name} differed from the frozen byte sequence.")
    print(f"PASS {name} matched {len(expected.splitlines()) - 1} vectors", flush=True)


def replay(name, command, cwd, expected):
    for run in (1, 2):
        actual = subprocess.check_output(command, cwd=cwd)
        compare(f"{name} run {run}", actual, expected)


def crosscheck(work, rustc, link, cpp, jdk):
    ext = ".exe" if os.name == "nt" else ""
    rs = work / ("samples" + ext)
    subprocess.run([*rustc, ROOT / "tests/crosscheck.rs", *link, "-o", rs], check=True)
    data = work / "rust.bin"
    with data.open("wb") as out:
        subprocess.run([rs], stdout=out, check=True)

    def match(name, command):
        ref = work / "oracle.bin"
        with ref.open("wb") as out:
            subprocess.run(command, stdout=out, check=True)
        if data.stat().st_size != 24 * (1 << 20) or not filecmp.cmp(data, ref, shallow=False):
            raise SystemExit(f"Native results differed from the {name} reference.")
        print(f"PASS {name} matched 1,048,576 records (u32, u64, f32, f64)")

    if cpp:
        if os.name == "nt":
            raise SystemExit("Use WSL2 or Linux for the C++ binary cross-check.")
        oracle = work / "oracle"
        subprocess.run([os.getenv("CXX", "c++"), "-std=c++20", "-O2", "-Wall", "-Wextra",
                        ROOT / "tests/crosscheck.cpp", "-o", oracle], check=True)
        match("C++", [oracle])
    if jdk:
        oracle = ["java", ROOT / "tests/Crosscheck.java"]
        match("SplittableRandom", oracle)
        with data.open("wb") as out:
            subprocess.run([rs, "split"], stdout=out, check=True)
        match("SplittableRandom.split()", [*oracle, "split"])


def build_library(work, i686=False):
    # No second implementation of the RNG. Remove the Rattle-only lines from
    # a temporary copy, leaving every executable expression unchanged.
    code = (ROOT / "src/lib.rt").read_text(encoding="utf-8").splitlines()
    runtime = [line for line in code if line != "#[total]" and not line.startswith("    ensures ")]
    (work / "lib.rs").write_text("\n".join(runtime) + "\n", encoding="utf-8")
    for module in (ROOT / "src").glob("*.rs"):
        shutil.copyfile(module, work / module.name)
    rustc = ["rustc", "--edition=2024", "-O", "-C", "overflow-checks=yes", "-D", "warnings"]
    if i686:
        rustc.extend(["--target=i686-unknown-linux-musl", "-C", "linker=rust-lld"])
    lib = work / "librattle_rng.rlib"
    subprocess.run([*rustc, "--crate-name", "rattle_rng", "--crate-type=lib",
                    work / "lib.rs", "-o", lib], check=True)
    return rustc, ["--extern", f"rattle_rng={lib}"]


def native(work, expected, cpp=False, jdk=False, i686=False):
    work.mkdir()
    rustc, link = build_library(work, i686)
    run = ["qemu-i386"] if i686 else []
    label = "i686 compatibility" if i686 else "Rust compatibility"
    ext = ".exe" if os.name == "nt" else ""
    tests = work / ("test_rng" + ext)
    exe = work / ("replay" + ext)
    subprocess.run([*rustc, "--test", ROOT / "tests/native.rs", *link, "-o", tests], check=True)
    subprocess.run([*run, tests, "--test-threads=1"], check=True)
    subprocess.run([*rustc, ROOT / "replay/src/main.rs", *link, "-o", exe], check=True)
    replay(label, [*run, exe], work, expected)
    if cpp or jdk:
        crosscheck(work, rustc, link, cpp, jdk)


def rattle(work, expected):
    workspace = ROOT.parent
    if ROOT.name != "rattle_rng" or not (workspace / "bazel/rules.bzl").is_file():
        raise SystemExit("Mount this folder at /opt/rattle/rattle/rattle_rng inside the toolchain.")
    if not os.access(workspace / "build/rattle", os.X_OK):
        raise SystemExit("The Rattle workspace needs its bootstrapped build/rattle executable.")
    subprocess.run([sys.executable, "-B", ROOT / "scripts/check_math.py",
                    workspace.parent / "antt"], check=True)
    launcher = work / "run-replay"
    subprocess.run(["bazel", "--batch", "run", "--define=checked=off",
                    f"--script_path={launcher}", "//rattle_rng/replay:replay"],
                   cwd=workspace, check=True)
    replay("Rattle", ["bash", launcher], workspace, expected)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true", help="also compile the executable code with rustc")
    parser.add_argument("--cpp", action="store_true", help="run --native plus the Linux C++20 cross-check")
    parser.add_argument("--jdk", action="store_true", help="run --native plus a JDK 17+ comparison")
    parser.add_argument("--i686", action="store_true", help="also test 32-bit Linux musl under qemu-i386")
    parser.add_argument("--rattle", action="store_true", help="check AnTT, build with Rattle and compare two runs")
    args = parser.parse_args()
    expected = FIXTURE.read_bytes()
    compare("Python reference", trace(), expected)
    with tempfile.TemporaryDirectory(prefix="rattle-rng-") as d:
        if args.native or args.cpp or args.jdk:
            native(Path(d) / "host", expected, args.cpp, args.jdk)
        if args.i686:
            native(Path(d) / "i686", expected, i686=True)
        if args.rattle:
            rattle(Path(d), expected)


if __name__ == "__main__":
    main()
