# Agent Instructions

Follow [CONTRIBUTING.md](./CONTRIBUTING.md). This file only adds what is
specific to coding agents.

## Project Layout

- `src/`: the `no_std` driver. `spec.rs` holds the register definitions,
  `backend/` the register access (port I/O, MMIO, custom), `lib.rs` the
  `Uart16550` device, and `tty.rs` the `Uart16550Tty` convenience layer.
- `tests/`: host tests, including a 16550A model that follows the Linux 8250
  driver (`linux_flow.rs`).
- `test/`: QEMU integration test (`make run`), a separate crate.
- `real-hw-test/`: UEFI application for real hardware, a separate crate with
  its own Nix flake.

## Working Rules

- Ground hardware behavior in the 16550 datasheet or the Linux 8250 driver,
  and cite it. Do not guess register semantics.
- Verify claims before stating them. Say what you ran and what you only
  reasoned about.
- Keep changes minimal: no speculative abstractions, options, or public API.
- Do not update lock files unless the task is a dependency update.
- Ask before running the QEMU-based tests in `test/` and `real-hw-test/`.
