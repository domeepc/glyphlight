# Contributing to Glyphlight

Bug reports, ideas and pull requests are welcome. Open an issue or a pull request on
[GitHub](https://github.com/domeepc/glyphlight), or write to
[domemdev+contribute@gmail.com](mailto:domemdev+contribute@gmail.com). For anything large, ask first.

A bug report helps most with the engine's version, your system and graphics card, what you expected, and a picture or
the few lines that show it. Say whether it also happens with `GLYPHLIGHT_TRACE=cpu`.

## Before a pull request

- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must be clean.
- Look at any visual change, wide and narrow: `cargo run --example demo -- --shot a.ppm`, then again with `560x900`
  at the end.
- After a change to the light or its shaders, run `cargo test --lib the_gpu_draws -- --ignored`. It needs a window and
  checks that the GPU and the CPU agree.
- After a shader change, run `cargo test translate_shaders -- --ignored` (needs podman).
- After a change to the C interface, run `cbindgen --config cbindgen.toml --output include/glyphlight.h`.

[CLAUDE.md](CLAUDE.md) has the layout of the code and its rules. What must change together is in
[.claude/pairs.md](.claude/pairs.md), the steps for a new dependency in [.claude/dependencies.md](.claude/dependencies.md).

## License

Unless you say otherwise, any contribution you submit for inclusion in Glyphlight, as defined in the Apache-2.0
license, is licensed under both [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE), as the engine is, without any
additional terms or conditions.
