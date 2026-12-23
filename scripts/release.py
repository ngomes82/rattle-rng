"""Check and package the release named by the newest entry in RELEASE.md.

The release version is the first `## <version> - <date>` heading. It must match
`MODULE.bazel`, so the registry module and the GitHub tag cannot drift apart.

The archive is built from `HEAD`, so commit the version bump before packaging.
"""
import argparse
import base64
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADING = re.compile(
    r"^##\s+(?P<version>\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)\s+-\s+"
    r"(?P<date>\d{4}-\d{2}-\d{2})\s*$",
    re.MULTILINE,
)
MODULE_VERSION = re.compile(r'\bversion\s*=\s*"([^"]+)"')
ARCHIVE = "rattle-rng-{version}.tar.gz"


def fail(message):
    raise SystemExit(f"release: {message}")


def read_release():
    text = (ROOT / "RELEASE.md").read_text(encoding="utf-8")
    headings = list(HEADING.finditer(text))
    if not headings:
        fail("RELEASE.md has no '## <version> - <date>' heading")

    first = headings[0]
    seen = set()
    for heading in headings:
        version = heading.group("version")
        if version in seen:
            fail(f"RELEASE.md lists {version} more than once")
        seen.add(version)

    rest = text[first.end():]
    end = re.search(r"^##\s+", rest, re.MULTILINE)
    body = (rest[:end.start()] if end else rest).strip()
    if not body:
        fail(f"RELEASE.md has no notes for {first.group('version')}")
    return first.group("version"), body


def read_module_version():
    text = (ROOT / "MODULE.bazel").read_text(encoding="utf-8")
    match = MODULE_VERSION.search(text)
    if not match:
        fail("MODULE.bazel has no version")
    return match.group(1)


def check():
    version, body = read_release()
    module = read_module_version()
    if version != module:
        fail(f"RELEASE.md names {version} but MODULE.bazel says {module}")
    return version, body


def package(outdir, asset_base_url):
    version, body = check()
    outdir.mkdir(parents=True, exist_ok=True)

    name = ARCHIVE.format(version=version)
    prefix = f"rattle-rng-{version}/"
    archive = outdir / name
    subprocess.run(
        ["git", "archive", "--format=tar.gz", f"--prefix={prefix}",
         "-o", str(archive), "HEAD"],
        cwd=ROOT, check=True,
    )

    digest = hashlib.sha256(archive.read_bytes()).digest()
    hex_digest = digest.hex()
    integrity = "sha256-" + base64.b64encode(digest).decode("ascii")
    (outdir / f"{name}.sha256").write_text(
        f"{hex_digest}  {name}\n", encoding="utf-8"
    )

    notes = [body, "", "### Release asset", "",
             f"`{name}` — `{integrity}`", "",
             "Bazel users can depend on the module by name:", "",
             "```starlark",
             f'bazel_dep(name = "rattle_rng", version = "{version}")',
             "```", ""]
    (outdir / "notes.md").write_text("\n".join(notes), encoding="utf-8")

    if asset_base_url:
        url = f"{asset_base_url.rstrip('/')}/{name}"
        source = {
            "integrity": integrity,
            "url": url,
            "strip_prefix": prefix.rstrip("/"),
        }
        (outdir / "source.json").write_text(
            json.dumps(source, indent=4) + "\n", encoding="utf-8"
        )

    print(version)
    print(f"{name} {integrity}")
    return version


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true",
                        help="print the release version after checking MODULE.bazel")
    action.add_argument("--package", type=Path, metavar="DIR",
                        help="write the source archive and release files to DIR")
    parser.add_argument("--asset-base-url",
                        help="release download URL prefix, used for source.json")
    args = parser.parse_args()

    if args.check:
        print(check()[0])
    else:
        package(args.package, args.asset_base_url)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(f"release: {error}")
