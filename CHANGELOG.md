# CHANGELOG

## Unreleased

## 0.10.0 - 2026-12-07

### Breaking Changes

- The prescaler division factor is removed. This non-standard register
  unintentionally came into the driver from the datasheet of one specific
  16550-compatible IP core, the SIDSA UART 16550. Standard 16550s don't have it,
  and drivers in practice, e.g., Linux, don't use it. The driver also never
  programmed it. Removed are `Config::prescaler_division_factor`, the last
  parameter of `calc_baud_rate()`, `calc_divisor()`, and `calc_frequency()`, the
  corresponding fields of `NonIntegerBaudRateError` and
  `NonIntegerDivisorError`, `offsets::PSD`, and `registers::PSD`. Instead of a
  factor `n`, pass `frequency / (n + 1)`.
- `ConfigRegisterDump::baud_rate()` returns `None` instead of panicking for a
  divisor of 0, which a UART can have if nobody programmed it.
- `calc_baud_rate()` returns the effective baud rate rounded to the nearest
  integer instead of failing when the divisor doesn't divide the clock exactly.
  `NonIntegerBaudRateError` is removed.
- `calc_divisor()` rounds to the nearest divisor instead of rejecting baud
  rates that the frequency can't produce exactly. It rejects divisors whose
  effective baud rate is off by more than the new `MAX_BAUD_RATE_ERROR_PERCENT`
  (4%) with the new `InvalidDivisorError::Inaccurate`.
  `InvalidDivisorError::NonInteger` and `NonIntegerDivisorError` are removed.
  A baud rate of 0 is reported as `OutOfRange` instead of panicking in debug
  builds.

### New Features

- `Uart16550::init()` accepts frequencies that aren't a multiple of the baud
  rate, e.g., the 100 MHz clock of QEMU's LoongArch `virt` machine, like Linux,
  EDK2, and coreboot do.

### Bug Fixes

- `ConfigRegisterDump::baud_rate()` no longer panics when the divisor doesn't
  divide the clock exactly, e.g., because firmware programmed it.

## 0.9.0 - 2026-10-16

This release makes the driver considerably more robust in production use on real
hardware. Tests against a model of a 16550A that follows the Linux 8250 driver,
created with LLM assistance and careful human review, found 12 bugs, all fixed
now. Most notably, devices without working FIFOs, such as a 16450, overran the
transmitter and hung the loopback self-test that `Uart16550Tty` always runs, and
internal register reads lost line errors and modem status changes.

Custom backends allow any kind of register access, e.g., port I/O via `tdcall`
or GHCB in confidential VMs, and `const fn` constructors let devices live in a
`static`.

### Breaking Changes

- The MSRV is now 1.91.0.
- `Backend` only has `read()` and `write()`. Use `PioBackend::base()`,
  `MmioBackend::base()`, and `MmioBackend::stride()` instead of
  `Backend::base()` and `Backend::stride()`.
- `RegisterAddress`, `PortIoAddress`, and `MmioAddress` are removed.
  `PioBackend::base()` returns a `u16` and `MmioBackend::base()` a
  `NonNull<u8>`.
- `Uart16550::config()` only returns the `Config`. Use the new
  `Uart16550::backend()` to access the backend.
- `InvalidAddressError` and `Uart16550TtyError` are no longer generic.
  `InvalidAddressError::InvalidBaseAddress` now holds the base address as
  `usize`.
- `calc_divisor()` reports divisors that don't fit into the 16-bit divisor
  latch instead of panicking. It and `InitError::InvalidBaudRate` now use the
  new `InvalidDivisorError`.
- `InitError` is `#[non_exhaustive]`.

### New Features

- Custom backends: `Backend` is no longer sealed and no longer requires `Send`.
  Pass your own `Backend` to the new `const fn` `Uart16550::new_with_backend()`
  or the new `Uart16550Tty::new_with_backend()`. `Uart16550` is `Send` if its
  backend is.
- `Uart16550::new_port()` is now a `const fn`. The new `const fn`
  `Uart16550::new_mmio_from_address()` takes the MMIO base address as
  `NonZeroUsize`, so MMIO devices can be placed in a `static` too.
  `Uart16550Tty::new_mmio_from_address()` is its counterpart.
- New `Uart16550::backend()` and `Uart16550::backend_mut()`. Raw register
  access via `backend_mut()` is discouraged; prefer the driver's methods.
- New `const fn` `Uart16550Tty::from_inner()` to wrap an existing device
  without re-initializing it.
- New `Uart16550::enable_interrupts()` and `Uart16550::disable_interrupts()`,
  e.g., for interrupt-driven transmission.
- New `Uart16550::fifo_enabled()` reports whether the FIFOs are really enabled,
  and `ISR::fifo_enabled()` is a convenience getter for the FIFO bits.

### Bug Fixes

- `init()`:
  - no longer leaves DLAB set if the baud rate is invalid,
  - no longer panics on baud rates too low for the 16-bit divisor latch,
  - discards stale received data also without FIFO.
- `init()` and `test_loopback()` detect whether the FIFOs are really enabled,
  e.g., not on a 16450, and sending no longer overruns the transmitter then.
- Sending and receiving no longer lose LSR error flags, and the CTS check and
  `check_connected()` no longer lose MSR change indicators. `lsr()` and `msr()`
  report them in addition to the current register value.
- `test_loopback()`:
  - no longer spins forever without FIFO,
  - leaves loopback mode also when it fails,
  - no longer leaves modem status changes behind,
  - disables interrupts during the test and lets a running transmission finish
    first.
- `embedded_io::Write::flush()` waits until the transmitter is empty.
- `check_present()` restores the scratch register.
- `calc_baud_rate()` no longer overflows for large inputs.

### Other

- The register offset check is now inlined, so it is optimized away for the
  constant offsets the driver uses.
- The docs of `ISR` mention its other name, Interrupt Identification Register
  (IIR), which some datasheets and Linux use.
- New tests against a model of a 16550A that follows the flows of the Linux
  8250 driver.
- All source files have SPDX license headers.

## 0.8.1 - 2026-09-14

- New public method `Uart16550::check_present()`: probes for a device through
  the scratch register. `Uart16550::init()` now delegates its existing presence
  check to it and still fails with `InitError::DeviceNotPresent`.

## 0.8.0 - 2026-08-16

- **Breaking:** `Config::default()` now disables **all** interrupts by default
  (was `IER::DATA_READY`).
- Made `Uart16550::init()` enable configured interrupts only at the end. Also
  documented when interrupts can still become pending.

## 0.7.0 - 2026-08-15

- **Breaking:** Changed the return type of `Uart16550::config(&self)` from
  `(&Config, &B::Address)` to `(&Config, &B)`
- **Breaking:** `ready_to_send()` (and `send_bytes()` in turn) doesn't check
  `MSR::CTS` anymore by default, as modern hardware tends to leave that pin
  disconnected. This behavior is configurable through
  `Config::check_cts_before_sending`. Additionally, for manual checks, users can
  check `if device.msr().contains(MSR::CTS) {}`.

## 0.6.0 - 2026-03-28

- Rename `Uart16550::try_send_bytes()` to `Uart16550::send_bytes()`
- Rename `Uart16550::try_receive_bytes()` to `Uart16550::receive_bytes()`
- New public methods:
  - `Uart16550::ready_to_receive()`
  - `Uart16550::ready_to_send()`
- Documentation improvements
- Internal safety fixes (there was no UB, just making the internal code more
  robust)
- `Uart16550::new_mmio()` and `Uart16550Ttty::new_mmio()` now accept a
  `NonNull<u8>` instead of a `*mut u8`. The recommended way to construct the
  MMIO address is to use:
  ```rust
  fn main() {
    // External MMIO address.
    let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
    let mmio_address = NonNull::new(mmio_address).unwrap();
    let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4).unwrap() };
  }
  ```

## 0.5.0 - 2026-03-20

- Complete rewrite of the crate
- The crate is by no means "minimalist" anymore. Now, `uart_16550`, is a simple
  yet highly configurable low-level driver for 16550 UART devices, typically
  known and used as serial ports or COM ports. Easy integration into Rust while
  providing fine-grained control where needed (e.g., for kernel drivers).
- Changes were made to use this on **real hardware**
- Common API for x86 port I/O and MMIO
- 100% typed spec

We thank all past contributors. We've decided to completely rewrite the crate
to clean up technical debt from the past, maintain the highest possible coding
and API standards, and to make this crate ready for usage on real hardware,
while keeping it easy to use in virtual machines.

### Special Thanks

Special Thanks to Philipp Oppermann (@phil-opp) and Martin Kröning (@mkroening)
for their very valuable review on the new crate!

### Migration to v0.5.0

**Old**

```rust
use uart_16550::SerialPort;

const SERIAL_IO_PORT: u16 = 0x3F8;

let mut serial_port = unsafe { SerialPort::new(SERIAL_IO_PORT) };
serial_port.init();

// Now the serial port is ready to be used. To send a byte:
serial_port.send(42);

// To receive a byte:
let data = serial_port.receive();
```

**New (Minimalistic)**

```rust
use uart_16550::{Config, Uart16550Tty};
use core::fmt::Write;

fn main() {
  // SAFETY: The address is valid and we have exclusive access.
  let mut uart = unsafe { Uart16550Tty::new_mmio(0x1000 as *mut _, 4, Config::default()).expect("should initialize device") };
  //                                    ^ or `new_port(0x3f8, Config::default())`
  uart.write_str("hello world\nhow's it going?");
}
```

**New (More low-level control)**

```rust
use uart_16550::{Config, Uart16550};

fn main() {
  // SAFETY: The address is valid and we have exclusive access.
  let mut uart = unsafe { Uart16550::new_mmio(0x1000 as *mut _, 4).expect("should be valid port") };
  //                                 ^ or `new_port(0x3f8)`
  uart.init(Config::default()).expect("should init device successfully");
  uart.test_loopback().expect("should have working loopback mode");
  uart.check_connected().expect("should have physically connected receiver");
  uart.send_bytes_exact(b"hello world!");
}
```

## 0.4.0 – 2025-07-24

- [Update `send` function to replace `\n` with `\r\n`](https://github.com/rust-osdev/uart_16550/pull/40)

## 0.3.2 – 2024-11-13

- Add `MmioSerialPort::new_with_stride` function ([#36](https://github.com/rust-osdev/uart_16550/pull/36))

## 0.3.1 – 2024-07-11

- Add `try_send_raw` and `try_receive` ([#34](https://github.com/rust-osdev/uart_16550/pull/34))
- Update bitflags dependency to version 2 ([#33](https://github.com/rust-osdev/uart_16550/pull/33))

## 0.3.0 – 2023-08-04

- Internal rewrite of port operations to work on both `x86` and `x86_64` ([#29](https://github.com/rust-osdev/uart_16550/pull/29))

## 0.2.19 – 2023-07-07

- Make crate usable for 32-bit `x86` ([#28](https://github.com/rust-osdev/uart_16550/pull/28))

## 0.2.18 – 2022-04-16

- Remove use of `stable` and `nightly` features ([#24](https://github.com/rust-osdev/uart_16550/pull/24))

## 0.2.17 – 2022-03-28

- Remove stabilized nightly feature 'const_ptr_offset' ([#22](https://github.com/rust-osdev/uart_16550/pull/22))

## 0.2.16 – 2022-01-08

- Add `send_raw()` function to allow sending arbitrary binary data using the serial port ([#21](https://github.com/rust-osdev/uart_16550/pull/21))

## 0.2.15 – 2021-06-06

- Add support for memory mapped UARTs ([#15](https://github.com/rust-osdev/uart_16550/pull/15))
- Improvements to new MMIO support ([#18](https://github.com/rust-osdev/uart_16550/pull/18))

## 0.2.14 – 2021-05-14

- `SerialPort::new()` no longer requires `nightly` feature ([#16](https://github.com/rust-osdev/uart_16550/pull/16))

## 0.2.13 – 2021-04-30

- Update x86_64 dependency and make it more robust ([#14](https://github.com/rust-osdev/uart_16550/pull/14))

## 0.2.12 – 2021-02-02

- Fix build on nightly by updating to x86_64 v0.13.2 ([#12](https://github.com/rust-osdev/uart_16550/pull/12))

## 0.2.11 – 2021-01-15

- Use stabilized `hint::spin_loop` instead of deprecated `atomic::spin_loop_hint`

## 0.2.10 – 2020-10-01

- Fix default feature breakage ([#11](https://github.com/rust-osdev/uart_16550/pull/11))

## 0.2.9 – 2020-09-29

- Update `x86_64` dependency to version `0.12.2`

## 0.2.8 – 2020-09-24

- Update `x86_64` dependency to version `0.12.1`

## 0.2.7

- Update `x86_64` dependency to version `0.11.0`

## 0.2.6

- Use `spin_loop_hint` while waiting for data ([#9](https://github.com/rust-osdev/uart_16550/pull/9))
- Update `x86_64` dependency to version `0.10.2`

## 0.2.5

- Support receiving bytes from serial ports ([#8](https://github.com/rust-osdev/uart_16550/pull/8))

## 0.2.4

- Enable usage with non-nightly rust ([#7](https://github.com/rust-osdev/uart_16550/pull/7))

## 0.2.3

- Cargo.toml: update x86_64 dependency ([#5](https://github.com/rust-osdev/uart_16550/pull/5))
- Switch CI to GitHub Actions ([#6](https://github.com/rust-osdev/uart_16550/pull/6))

## 0.2.2

- Update internal x86_64 dependency to version 0.8.3 ([#4](https://github.com/rust-osdev/uart_16550/pull/4))

## 0.2.1

- Update to x86_64 0.7.3 and bitflags 1.1.0 ([#1](https://github.com/rust-osdev/uart_16550/pull/1))
- Document how serial port is configured by default ([#2](https://github.com/rust-osdev/uart_16550/pull/1))
