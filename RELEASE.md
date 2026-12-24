# Releases

The newest entry here names the release that CI publishes. Its version must
match `MODULE.bazel`. To publish, add an entry with the new version and set the
same version in `MODULE.bazel`; pushing that commit to `main` creates the
`v<version>` tag, the source archive and the registry `source.json`.

## 0.1.0-preview.4 - 2026-12-23

- Add `MODULE.bazel` and `BUILD.bazel` so that Bazel users can depend on
  `rattle_rng` by name through the Rattle on Legs registry.
- Add the MIT licence.
- Publish a source archive and `source.json` from CI, after the Python
  reference vectors, the native Rust checks and the Rattle proof build pass.
- Move the threaded replay example into the root package so that it builds both
  in a Rattle checkout and from the published module.
- Document the consumer's pinned `git_override` for Rattle, since the toolchain
  is not in a registry yet, and state that the generators are not for secrets.
- Record this release history in `RELEASE.md`.

## 0.1.0-preview.3 - 2026-12-18

- Shared seeded SplitMix32 and SplitMix64 simulation streams with native and
  portable replay.

## 0.1.0-preview.2 - 2026-12-18

- JDK-compatible SplitMix32 and SplitMix64 with a shared 64-bit index and a
  portable 32-bit kernel.

## 0.1.0-preview.1 - 2026-12-18

- First preview. Positional SquirrelNoise5 and SplitMix64; superseded by the
  seeded SplitMix streams in preview 2.
