# silicon_01

SILICON 01: FIRST LIGHT, a looping short rendered by the `engine` and `cpu_rasteriser` crates of [costott/cpu_rasteriser](https://github.com/costott/cpu_rasteriser). The README describes the film, its flags and `media.sh`.

## Engine dependency

Both crates are git dependencies pinned to one commit (`rev` in `Cargo.toml`). Moving to a newer engine is a change of its own: bump the `rev`, fix what breaks, and confirm the film is unchanged (see Validation).

## Building

The development laptop has 16 GB of RAM, and a release build of the film peaks at about 4.4 GB. Run one cargo build at a time, with `-j 2`, after checking free memory. A release build takes about 10 minutes.

## Validation

| Check | Command |
|---|---|
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --all-targets -j 2 -- -D warnings` |
| Test | `cargo test -j 2` |

The film is deterministic: equal code and engine give pixel-identical stills (`--shots <dir> --at <times>`) and byte-identical soundtracks (`--soundtrack <file.wav>`). Compare both against the previous build to show a change leaves the rest of the film alone.

## Media

- Sound-only changes: rebuild, then `./media.sh audio <existing video.mp4> <out.mp4>`; the frames needn't be recorded again.
- Picture changes need a new recording (`./media.sh video`).
- Frame spans are cached under `target/silicon_01_media/` and grow to tens of gigabytes; delete old ones.
