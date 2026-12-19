"""Run Dieharder 3.31.1 cases on disjoint ranges of SplitMix32."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess


def cases():
    sizes = {200: range(1, 13), 201: range(2, 6), 202: range(2, 6), 203: range(33)}
    for test in [*range(18), 100, 101, 102, *range(200, 210)]:
        for n in sizes.get(test, [None]):
            yield test, n


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="folder containing feed32")
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    logs = args.directory / "dieharder"
    logs.mkdir(exist_ok=True)

    def run(case):
        i, (test, n) = case
        start = (256 + i) << 48
        command = ["dieharder", "-g", "200", "-S", "1", "-d", str(test)]
        if n is not None:
            command.extend(["-n", str(n)])
        source = [args.directory.resolve() / "feed32", str(start), "0", "split"]
        with subprocess.Popen(source, stdout=subprocess.PIPE) as producer:
            try:
                report = subprocess.check_output(command, stdin=producer.stdout)
            finally:
                producer.stdout.close()
        if producer.returncode or not any(s in report for s in (b"PASSED", b"WEAK", b"FAILED")):
            raise RuntimeError(f"Case {i} failed to finish")
        (logs / f"{i:02d}.log").write_bytes(report)
        print(i, start, test, n, flush=True)

    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        list(pool.map(run, reversed(list(enumerate(cases())))))


if __name__ == "__main__":
    main()
