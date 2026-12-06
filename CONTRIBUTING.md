# Contributing

Contributions are welcome. Before you open a pull request, run:

```console
cargo fmt --all -- --check
cargo clippy --all-targets
cargo test --all-features
typos
```

## Guidelines

- Follow the 16550 specification. Where it leaves room, follow the Linux 8250
  driver, and cite your source.
- Keep changes and the public API minimal. The crate is `no_std` and
  allocation-free.
- Bug fixes come with a test that fails without the fix, ideally against the
  16550A model in [`tests/linux_flow.rs`](./tests/linux_flow.rs).
- Commits: `<component>: <title>`, e.g. `uart: restore MCR when the loopback
  test fails`, one concern per commit, and a body that explains _why_.
- Add an entry for user-visible changes to the `Unreleased` section of
  [CHANGELOG.md](./CHANGELOG.md).

## AI Tools

AI tools are welcome, but a human must understand, review, and test every
change. Disclose non-trivial AI use in the PR description.
