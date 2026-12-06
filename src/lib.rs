// SPDX-License-Identifier: MIT OR Apache-2.0

// Automatically add badges for cfg feature gates in documentation.
// https://doc.rust-lang.org/unstable-book/language-features/doc-cfg.html
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # uart_16550
//!
//! Simple yet highly configurable low-level driver for
//! [16550 UART devices][uart], typically known and used as serial ports or
//! COM ports. Easy integration into Rust while providing fine-grained control
//! where needed (e.g., for kernel drivers).
//!
//! The "serial device" or "COM port" in typical x86 machines is almost always
//! backed by a **16550 UART devices**, may it be physical or emulated. This
//! crate offers convenient and powerful abstractions for these devices, and
//! also works for other architectures, such as ARM or RISC-V, by offering
//! support for MMIO-mapped devices. Custom backends (e.g., hypercall-based I/O
//! in confidential VMs) are also supported, see the [`backend`] module.
//!
//! Serial ports are especially useful for debugging or operating system
//! learning projects. See [`Uart16550`] to get started.
//!
//! ## Features
//!
//! - ✅ Full configure, transmit, receive, and interrupt support for UART
//!   16550–compatible devices
//! - ✅ High-level, ergonomic abstractions and types paired with support for
//!   plain integers
//! - ✅ Straightforward to integrate, highly configurable when needed
//! - ✅ Validated on **real hardware** as well as across different virtual
//!   machines
//! - ✅ Fully type-safe and derived directly from the official
//!   [specification][uart]
//! - ✅ Supports **x86 port-mapped I/O**, **memory-mapped I/O** (MMIO), as well
//!   as custom backends.
//! - ✅ `no_std`-compatible and allocation-free by design
//! - ✅ Compatible with all architectures supported by Rust (x86/x86_64, ARM,
//!   RISC-V, ...)
//!
//! ## Focus, Scope & Limitations
//!
//! While serial ports are often used in conjunction with VT102-like terminal
//! emulation, the primary focus of this crate is strict specification
//! compliance and convenient direct access to the underlying hardware for
//! transmitting and receiving bytes, including all necessary device
//! configuration.
//!
//! For basic terminal-related functionality, such as newline normalization and
//! backspace handling, we provide [`Uart16550Tty`] as a **basic** convenience
//! layer.
//!
//! # Overview
//!
//! Use [`Uart16550Tty`] for a quick start to write to a terminal via your
//! serial connection. For more fine-grained low-level control, please have a
//! look at [`Uart16550`] instead.
//!
//! Both types are generic over a [`Backend`], which performs the register
//! accesses: [`PioBackend`] for x86 port I/O, [`MmioBackend`] for MMIO, or your
//! own backend for anything else, e.g., hypercall-based I/O in confidential
//! VMs. See the [`backend`] module.
//!
//! The following examples show usage of [`Uart16550`].
//!
//! # Example (Minimal - x86 Port IO)
//!
#![cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    doc = "```rust,no_run"
)]
#![cfg_attr(
    not(any(target_arch = "x86", target_arch = "x86_64")),
    doc = "```rust,ignore"
)]
//! use uart_16550::{Config, Uart16550};
//!
//! // SAFETY: The port is valid and we have exclusive access.
//! let mut uart = unsafe { Uart16550::new_port(0x3f8).unwrap() };
//! uart.init(Config::default()).expect("should init device successfully");
//! uart.send_bytes_exact(b"hello world!");
//! ```
//!
//! # Example (Minimal - MMIO)
//!
//! ```rust,no_run
//! use uart_16550::{Config, Uart16550};
//! use core::ptr::{self, NonNull};
//!
//! let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
//! let mmio_address = NonNull::new(mmio_address).unwrap();
//!
//! // SAFETY: The address is valid and we have exclusive access.
//! let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4).unwrap() };
//! uart.init(Config::default()).expect("should init device successfully");
//! uart.send_bytes_exact(b"hello world!");
//! ```
//!
//! # Example (Recommended)
//!
//! ```rust,no_run
//! use uart_16550::{Config, Uart16550};
//! use core::ptr::{self, NonNull};
//!
//! let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
//! let mmio_address = NonNull::new(mmio_address).unwrap();
//!
//! // SAFETY: The address is valid and we have exclusive access.
//! let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4).expect("should be valid port") };
//! //                                 ^ or `new_port(0x3f8)`
//! uart.init(Config::default()).expect("should init device successfully");
//! uart.test_loopback().expect("should have working loopback mode");
//! // Note: Might fail on real hardware with some null-modem cables, e.g.,
//! // without DSR and CTS. Sending and receiving data can still work then.
//! if uart.check_connected().is_err() {
//!     // Handle as appropriate, e.g., log a warning.
//! }
//! uart.send_bytes_exact(b"hello world!");
//! ```
//!
//! See [`Uart16550`] for more details.
//!
//! # Testing on Real Hardware
//!
//! ## Establish a Serial Connection and Test Using Linux
//!
//! You need two machines, one must have a physical COM1 port. In this example,
//! we're using Linux.
//!
//! Connect your COM1 port to another computer. You will need:
//!
//! - Cable: COM1 pin-out to DE9 (RS-232)
//! - Cable: DE-9 (RS-232) to USB Serial
//! - Null modem component (can be a cable or adapter): This enables
//!   point-to-point communication by crossing the RX and TX lines of both
//!   communication partners.
//!
//! Test serial connection works:
//! - Machine 1: `$ sudo minicom -D /dev/ttyS0`
//! - Machine 2: `$ sudo minicom -D /dev/ttyUSB0`
//!
//! Most likely, both Linux machines will use the default baud rate of
//! [`BaudRate::Baud9600`]. If not, boot the Linux machines with an
//! [updated command line][linux-serial-console-doc].
//!
//! If you can send data between both parties, you can proceed with the next
//! step.
//!
//! ## Test This Driver
//!
//! Build your own (mini) operating system using this driver and check if you
//! can receive data from Machine 2 (see above) or send data to it.
//!
//! A relatively easy and flexible approach is to build a UEFI application and
//! copy the resulting EFI file onto a USB stick with a bootable partition
//! to path `EFI\BOOT\BOOTX64.EFI`.
//!
//! The workflow with `minicom` on Machine 2 is the same.
//!
//!
//! [linux-serial-console-doc]: https://docs.kernel.org/admin-guide/serial-console.html
//! [uart]: https://en.wikipedia.org/wiki/16550_UART

#![no_std]
#![deny(
    clippy::all,
    clippy::cargo,
    clippy::nursery,
    clippy::must_use_candidate,
    clippy::missing_safety_doc,
    clippy::undocumented_unsafe_blocks,
    clippy::needless_pass_by_value
)]
#![deny(missing_docs)]
#![deny(missing_debug_implementations)]
#![deny(rustdoc::all)]

#[cfg(test)]
extern crate std;

pub use crate::config::*;
pub use crate::error::*;
pub use crate::tty::*;

#[cfg(any(target_arch = "x86", target_arch = "x86_64", doc))]
use crate::backend::PioBackend;
use crate::backend::{Backend, MmioBackend};
use crate::spec::registers::{DLL, DLM, FCR, IER, ISR, LCR, LSR, MCR, MSR, SPR, offsets};
use crate::spec::{FIFO_SIZE, NUM_REGISTERS, calc_baud_rate, calc_divisor};
use core::cmp;
use core::hint;
use core::num::{NonZeroU8, NonZeroUsize};
use core::ptr::{self, NonNull};

pub mod backend;
pub mod spec;

mod config;
#[cfg(feature = "embedded-io")]
mod embedded_io;
mod error;
mod tty;

/// Powerful abstraction over a [16550 UART device][uart] with access to
/// low-level details paired with strong flexibility for higher-level layers.
///
/// All reads and writes involving device register from/to that device operate
/// on the underlying hardware.
///
/// This type is generic over its [`Backend`], which performs the register
/// accesses. See the section on backends below.
///
/// # Example (Minimal - x86 Port IO)
///
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    doc = "```rust,no_run"
)]
#[cfg_attr(
    not(any(target_arch = "x86", target_arch = "x86_64")),
    doc = "```rust,ignore"
)]
/// use uart_16550::{Config, Uart16550};
///
/// // SAFETY: The port is valid and we have exclusive access.
/// let mut uart = unsafe { Uart16550::new_port(0x3f8).unwrap() };
/// uart.init(Config::default()).expect("should init device successfully");
/// uart.send_bytes_exact(b"hello world!");
/// ```
///
/// # Example (Minimal - MMIO)
///
/// ```rust,no_run
/// use uart_16550::{Config, Uart16550};
/// use core::ptr::{self, NonNull};
///
/// let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
/// let mmio_address = NonNull::new(mmio_address).unwrap();
///
/// // SAFETY: The address is valid and we have exclusive access.
/// let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4).unwrap() };
/// uart.init(Config::default()).expect("should init device successfully");
/// uart.send_bytes_exact(b"hello world!");
/// ```
///
/// # Example (Recommended)
///
/// ```rust,no_run
/// use uart_16550::{Config, Uart16550};
/// use core::ptr::{self, NonNull};
///
/// let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
/// let mmio_address = NonNull::new(mmio_address).unwrap();
///
/// // SAFETY: The address is valid and we have exclusive access.
/// let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4).expect("should be valid port") };
/// //                                 ^ or `new_port(0x3f8)`
/// uart.init(Config::default()).expect("should init device successfully");
/// uart.test_loopback().expect("should have working loopback mode");
/// // Note: Might fail on real hardware with some null-modem cables, e.g.,
/// // without DSR and CTS. Sending and receiving data can still work then.
/// if uart.check_connected().is_err() {
///     // Handle as appropriate, e.g., log a warning.
/// }
/// uart.send_bytes_exact(b"hello world!");
/// ```
///
/// # Sending and Receiving Data
///
/// The API provides both **non-blocking (`try_*`)** and
/// **blocking (`*_exact`)** variants for transmitting and receiving data:
///
/// ## Non-blocking
///
/// - [`Uart16550::try_send_byte`]: Attempt to transmit a single byte.
/// - [`Uart16550::send_bytes`]: Transmit multiple bytes without blocking,
///   returning the number of bytes written.
/// - [`Uart16550::try_receive_byte`]: Attempt to receive a single byte.
/// - [`Uart16550::receive_bytes`]: Read bytes into a buffer without blocking,
///   returning the number of bytes read.
///
/// These methods return immediately if the hardware can't complete the
/// operation.
///
/// ## Blocking
///
/// - [`Uart16550::send_bytes_exact`]: Transmit all bytes, looping until the
///   entire buffer has been written.
/// - [`Uart16550::receive_bytes_exact`]: Receive bytes until the provided
///   buffer is filled.
///
/// These methods spin until completion.
///
/// # Backends
///
/// The [`Backend`] performs the register accesses. It is determined by the
/// constructor:
///
/// - [`Uart16550::new_port()`]: [`PioBackend`] for x86 port I/O, which is
///   typical on x86.
/// - [`Uart16550::new_mmio()`] and [`Uart16550::new_mmio_from_address()`]:
///   [`MmioBackend`] for MMIO, which is typical on other platforms.
/// - [`Uart16550::new_with_backend()`]: your own [`Backend`], e.g., for
///   hypercall-based I/O in confidential VMs.
///
/// [`Uart16550::backend()`] and [`Uart16550::backend_mut()`] give access to
/// the backend.
///
/// # Synchronous, Asynchronous, and Interrupt-driven Operation
///
/// This is a **synchronous** driver that exposes interrupt configuration,
/// making it possible to build an asynchronous, interrupt-driven driver on top.
///
/// Interrupts can be enabled already in [`Uart16550::init()`] via
/// [`Config::interrupts`], or later via [`Uart16550::enable_interrupts()`].
///
/// # Hints for Usage on Real Hardware
///
/// Please note that real hardware often behaves quite differently. Just because
/// this works in a VM (e.g., Cloud Hypervisor and VMM), your application
/// doesn't necessarily work on real hardware. You might need to fiddle with
/// the configuration or perform more research for potential hardware quirks
/// of your system.
///
/// [uart]: https://en.wikipedia.org/wiki/16550_UART
#[derive(Debug)]
pub struct Uart16550<B: Backend> {
    backend: B,
    /// The currently active config.
    config: Config,
    /// Whether the FIFOs are enabled in hardware.
    fifo_enabled: bool,
    /// LSR error bits that internal reads observed but couldn't report.
    lsr_saved: LSR,
    /// MSR delta bits that internal reads observed but couldn't report.
    msr_saved: MSR,
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", doc))]
impl Uart16550<PioBackend> {
    /// Creates a new [`Uart16550`] backed by x86 port I/O.
    ///
    /// # Arguments
    ///
    /// - `base_address`: Base address of the UART.
    ///
    /// # Example
    ///
    #[cfg_attr(
        any(target_arch = "x86", target_arch = "x86_64"),
        doc = "```rust,no_run"
    )]
    #[cfg_attr(
        not(any(target_arch = "x86", target_arch = "x86_64")),
        doc = "```rust,ignore"
    )]
    /// use uart_16550::Uart16550;
    /// use uart_16550::backend::PioBackend;
    ///
    /// const fn com1() -> Uart16550<PioBackend> {
    ///     // SAFETY: The port is valid and we have exclusive access.
    ///     // `Result::unwrap()` is not usable in const contexts.
    ///     match unsafe { Uart16550::new_port(0x3f8) } {
    ///         Ok(uart) => uart,
    ///         Err(_) => panic!("should be a valid port"),
    ///     }
    /// }
    ///
    /// static COM1: std::sync::Mutex<Uart16550<PioBackend>> = std::sync::Mutex::new(com1());
    /// ```
    ///
    /// # Safety
    ///
    /// Callers must ensure that the base port is valid and safe to use for the
    /// **whole lifetime** of the device. Further, all [`NUM_REGISTERS`]
    /// registers must be safely reachable from the base address.
    pub const unsafe fn new_port(base_port: u16) -> Result<Self, InvalidAddressError> {
        if base_port.checked_add(NUM_REGISTERS as u16 - 1).is_none() {
            return Err(InvalidAddressError::InvalidBaseAddress(base_port as usize));
        }

        let backend = PioBackend { base: base_port };
        // SAFETY: The caller ensured that the port is valid.
        Ok(unsafe { Self::new_with_backend(backend) })
    }
}

impl Uart16550<MmioBackend> {
    /// Creates a new [`Uart16550`] backed by MMIO.
    ///
    /// # Arguments
    ///
    /// - `base_address`: Base address of the UART.
    /// - `stride`: The stride is the fixed byte distance in physical address
    ///   space between consecutive logical registers, i.e. how much the address
    ///   increases when moving from one register index to the next. Typical
    ///   values are `1`, `2`, `4`, and `8` - depending on your hardware/board.
    ///
    /// # Safety
    ///
    /// Callers must ensure that the base address is valid and safe to use for
    /// the **whole lifetime** of the device. Further, all [`NUM_REGISTERS`]
    /// registers must be safely reachable from the base address.
    pub unsafe fn new_mmio(
        base_address: NonNull<u8>,
        stride: u8,
    ) -> Result<Self, InvalidAddressError> {
        Self::check_mmio(base_address.addr().get(), stride)?;
        let backend = MmioBackend {
            base: base_address,
            stride: NonZeroU8::new(stride)
                .expect("check_mmio() should have rejected a zero stride"),
        };
        // SAFETY: The caller ensured that the address is valid.
        Ok(unsafe { Self::new_with_backend(backend) })
    }

    /// Creates a new [`Uart16550`] backed by MMIO from an integer address.
    ///
    /// The pointer is created with [`ptr::with_exposed_provenance_mut()`].
    ///
    /// ```rust,no_run
    /// use core::num::NonZeroUsize;
    /// use uart_16550::Uart16550;
    /// use uart_16550::backend::MmioBackend;
    ///
    /// const fn uart() -> Uart16550<MmioBackend> {
    ///     let address = NonZeroUsize::new(0x1000).unwrap();
    ///     // SAFETY: The address is valid and we have exclusive access.
    ///     // `Result::unwrap()` is not usable in const contexts.
    ///     match unsafe { Uart16550::new_mmio_from_address(address, 4) } {
    ///         Ok(uart) => uart,
    ///         Err(_) => panic!("should be a valid address"),
    ///     }
    /// }
    ///
    /// static UART: std::sync::Mutex<Uart16550<MmioBackend>> = std::sync::Mutex::new(uart());
    /// ```
    ///
    /// # Arguments
    ///
    /// See [`Self::new_mmio()`], with the exception that `base_address` is an
    /// integer instead of a pointer.
    ///
    /// # Safety
    ///
    /// See [`Self::new_mmio()`].
    pub const unsafe fn new_mmio_from_address(
        base_address: NonZeroUsize,
        stride: u8,
    ) -> Result<Self, InvalidAddressError> {
        if let Err(e) = Self::check_mmio(base_address.get(), stride) {
            return Err(e);
        }
        let ptr = ptr::with_exposed_provenance_mut::<u8>(base_address.get());
        // SAFETY: The address is non-zero, so the pointer is non-null.
        let ptr = unsafe { NonNull::new_unchecked(ptr) };
        let backend = MmioBackend {
            base: ptr,
            stride: NonZeroU8::new(stride)
                .expect("check_mmio() should have rejected a zero stride"),
        };
        // SAFETY: The caller ensured that the address is valid.
        Ok(unsafe { Self::new_with_backend(backend) })
    }

    /// Checks that the stride is valid and that all registers fit into the
    /// address space.
    const fn check_mmio(address: usize, stride: u8) -> Result<(), InvalidAddressError> {
        if stride == 0 || !stride.is_power_of_two() {
            return Err(InvalidAddressError::InvalidStride(stride));
        }

        if address
            .checked_add((NUM_REGISTERS - 1) * stride as usize)
            .is_none()
        {
            return Err(InvalidAddressError::InvalidBaseAddress(address));
        }

        Ok(())
    }
}

impl<B: Backend> Uart16550<B> {
    /// Creates a new [`Uart16550`] with a custom [`Backend`].
    ///
    /// Use this if neither [`Self::new_port()`] nor [`Self::new_mmio()`] fit,
    /// for example because register accesses must go through a hypervisor
    /// interface. See the [`backend`] module for an example.
    ///
    /// # Safety
    ///
    /// Callers must ensure that the backend provides valid and safe access to
    /// all [`NUM_REGISTERS`] registers for the **whole lifetime** of the
    /// device.
    pub const unsafe fn new_with_backend(backend: B) -> Self {
        Self {
            backend,
            // Will be replaced by the actual config in init() afterwards.
            config: Config::DEFAULT,
            // Until init() checks the hardware, assume the default config.
            fifo_enabled: Config::DEFAULT.fifo_trigger_level.is_some(),
            lsr_saved: LSR::empty(),
            msr_saved: MSR::empty(),
        }
    }

    /* ----- Init, Setup, Tests --------------------------------------------- */

    /// Checks if a device answers at the base address by checking the [`SPR`]
    /// register.
    pub fn check_present(&mut self) -> bool {
        // Others may use the scratch register, so restore it.
        let old_spr = self.spr();
        let present = [0x42, 0x73].into_iter().all(|pattern| {
            // SAFETY: We operate on valid register addresses.
            unsafe {
                self.backend.write(offsets::SPR as u8, pattern);
                self.backend.read(offsets::SPR as u8) == pattern
            }
        });
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::SPR as u8, old_spr);
        }
        present
    }

    /// Initializes the devices according to the provided [`Config`] including a
    /// few typical as well as opinionated settings.
    ///
    /// This function first calls [`Self::check_present`] and fails with
    /// [`InitError::DeviceNotPresent`] if no device answers.
    ///
    /// It is **recommended** to call [`Self::test_loopback`] next to check that
    /// the device works. Further, a call to [`Self::check_connected`] helps to
    /// detect if a remote is connected.
    ///
    /// # Interrupts
    ///
    /// As one of its first steps, this function disables all device interrupts.
    /// The interrupts selected in the [`Config`] are enabled again only at the
    /// very end of the initialization sequence.
    ///
    /// An interrupt may still become pending after the configured interrupts
    /// have been enabled but before this function returns, for example because
    /// data arrives asynchronously.
    ///
    /// [`IER::THR_EMPTY`] is a special case. As the transmitter is empty at the
    /// end of initialization, enabling it immediately triggers an interrupt on
    /// most devices, but not on all. See [`Self::enable_interrupts`].
    ///
    /// **Recommendation:** Therefore, when using the device in an
    /// interrupt-driven setup, it is safest to call this function from an
    /// interrupt-free section.
    ///
    /// # Caution
    ///
    /// Callers must ensure that using this type with the underlying hardware
    /// is done only in a context where such operations are valid and safe
    /// (e.g., you have exclusive device access).
    ///
    /// Further, the serial config must match the expectations of the receiver
    /// on the other side. Otherwise, garbage will be received.
    pub fn init(&mut self, config: Config) -> Result<(), InitError> {
        // Validate the config before touching the device.
        let divisor = calc_divisor(config.frequency, config.baud_rate.to_integer())
            .map_err(InitError::InvalidBaudRate)?;

        // It is important to set this early as some helpers rely on that.
        self.config = config;

        if !self.check_present() {
            return Err(InitError::DeviceNotPresent);
        }

        // Clear DLAB.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::LCR as u8, 0);
        }

        // Disable all interrupts (for now).
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::IER as u8, 0);
        }

        // Set baud rate.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            // Set Divisor Latch Access Bit (DLAB) to access DLL and DLM next
            self.backend.write(offsets::LCR as u8, LCR::DLAB.bits());

            let low = (divisor & 0xff) as u8;
            let high = ((divisor >> 8) & 0xff) as u8;
            self.backend.write(offsets::DLL as u8, low);
            self.backend.write(offsets::DLM as u8, high);

            // Clear DLAB
            self.backend.write(offsets::LCR as u8, 0);
        }

        // Set line control register.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            let mut lcr = LCR::from_bits_retain(0);
            lcr = lcr.set_word_length(self.config.data_bits);
            if self.config.extra_stop_bits {
                lcr |= LCR::MORE_STOP_BITS;
            }
            lcr = lcr.set_parity(self.config.parity);
            // don't set break
            // don't set DLAB
            self.backend.write(offsets::LCR as u8, lcr.bits());
        }

        // SAFETY: We have exclusive access to the device.
        unsafe {
            self.configure_fcr();
        }

        // Discard stale data, like Linux does. Without FIFO, FCR can't clear
        // it. Do this before signaling readiness via DTR and RTS.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            for _ in 0..=FIFO_SIZE {
                let lsr = LSR::from_bits_retain(self.backend.read(offsets::LSR as u8));
                if !lsr.contains(LSR::DATA_READY) {
                    break;
                }
                let _ = self.backend.read(offsets::DATA as u8);
            }
        }

        // Set modem control register.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            let mut mcr = MCR::from_bits_retain(0);
            // signal that we are powered on and configured
            // (assert MSR::DSR on remote)
            mcr |= MCR::DTR;
            // signal that we are ready to receive data
            // (assert MSR::CTS on remote)
            mcr |= MCR::RTS;
            // enable interrupt routing to the interrupt controller
            // (so far individual interrupts are still disabled in IER).
            // The driver controcls interrupts only via IER and keeps OUT2
            // set.
            mcr |= MCR::OUT_2_INT_ENABLE;

            self.backend.write(offsets::MCR as u8, mcr.bits());
        }

        // In case there is anything in THR, THR's FIFO or TSR (for
        // example because the device was already initialized by another
        // driver), we wait for the data to be drained. This way, we can ensure
        // that on real hardware, the first bits of the payload don't get
        // corrupted.
        //
        // Note that drain time depends on the configured baud rate - at low
        // baud rates (e.g. 9600) this may block for up to ~16 ms if the FIFO is
        // full.
        //
        // The data is also drained if no one is connected to the port, so we
        // can't get stuck here.
        loop {
            let lsr = self.read_lsr();
            if lsr.contains(LSR::TRANSMITTER_EMPTY) {
                break;
            } else {
                hint::spin_loop()
            }
        }

        // Bring status bits into a clean state, like Linux does in
        // `serial8250_clear_interrupts()`.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            // Clear receiver line-status deltas / interrupt indicators.
            let _ = self.backend.read(offsets::LSR as u8);
            // Clear pending interrupt indications.
            let _ = self.backend.read(offsets::ISR as u8);
            // Clear modem-status deltas.
            let _ = self.backend.read(offsets::MSR as u8);
        }
        self.lsr_saved = LSR::empty();
        self.msr_saved = MSR::empty();

        // Set interrupts as the last step.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend
                .write(offsets::IER as u8, self.config.interrupts.bits());
        }
        Ok(())
    }

    /// Tests the device in loopback mode.
    ///
    /// It is **recommended** to call this function **after** [`Self::init`].
    ///
    /// # Caution
    ///
    /// - No other data **must** be send over the device while this test isn't
    ///   finished
    /// - The FIFO will be re-configured by this test.
    // NEVER CHANGE this function without testing on real hardware!
    pub fn test_loopback(&mut self) -> Result<(), LoopbackError> {
        let old_mcr = self.mcr();
        let old_ier = self.ier();

        // Let a running transmission finish, so it isn't cut off or looped
        // back.
        while !self.read_lsr().contains(LSR::TRANSMITTER_EMPTY) {
            hint::spin_loop();
        }
        // Errors caused by the test itself are no news for the caller.
        let old_lsr_saved = self.lsr_saved;
        let old_msr = self.read_msr();

        // Disable interrupts, so that no interrupt handler takes the
        // looped-back data.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::IER as u8, 0);
        }

        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend
                .write(offsets::MCR as u8, MCR::LOOP_BACK.bits());
        }

        let result = self.test_loopback_in_loopback_mode();

        // Restore MCR on all paths, so the device doesn't stay in loopback
        // mode.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            // Entering and leaving loopback mode changes the modem lines.
            // Clear the resulting change indicators, which would otherwise
            // raise a spurious modem status interrupt. Keep OUT2 cleared
            // meanwhile, so this doesn't briefly assert the IRQ line.
            let mcr = old_mcr - MCR::OUT_2_INT_ENABLE;
            self.backend.write(offsets::MCR as u8, mcr.bits());
            let msr = MSR::from_bits_retain(self.backend.read(offsets::MSR as u8));
            self.backend.write(offsets::MCR as u8, old_mcr.bits());
            self.msr_saved |= Self::modem_line_changes(old_msr, msr);
        }

        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::IER as u8, old_ier.bits());
        }
        self.lsr_saved = old_lsr_saved;

        result
    }

    /// Returns the change indicators for the modem lines that changed from
    /// `old` to `new`.
    fn modem_line_changes(old: MSR, new: MSR) -> MSR {
        let changed = old ^ new;
        let mut changes = MSR::empty();
        if changed.contains(MSR::CTS) {
            changes |= MSR::DELTA_CTS;
        }
        if changed.contains(MSR::DSR) {
            changes |= MSR::DELTA_DSR;
        }
        if changed.contains(MSR::CD) {
            changes |= MSR::DELTA_CD;
        }
        // Only the trailing edge of RI is reported.
        if changed.contains(MSR::RI) && !new.contains(MSR::RI) {
            changes |= MSR::TRAILING_EDGE_RI;
        }
        changes
    }

    /// The part of [`Self::test_loopback`] that runs in loopback mode.
    fn test_loopback_in_loopback_mode(&mut self) -> Result<(), LoopbackError> {
        /// Single test byte. Chosen arbitrarily.
        const TEST_BYTE: u8 = 0x42;
        /// Test message. Must be smaller than [`FIFO_SIZE`].
        const TEST_MESSAGE: [u8; FIFO_SIZE] = *b"hello world!1337";

        // SAFETY: We have exclusive access to the device.
        unsafe {
            // Reset send and receive FIFOs.
            self.configure_fcr();
        }

        // Drain any data that might be still there
        while self.receive_bytes(&mut [0]) > 0 {}

        // First: check a single byte
        {
            self.try_send_byte(TEST_BYTE)
                .map_err(LoopbackError::SendError)?;

            let mut read_buf = [0];
            // Tests on real hardware showed that there can be a short delay
            // until we can read the data. Therefore, we use the blocking
            // API rather than `try_receive_byte()`.
            self.receive_bytes_exact(&mut read_buf);
            let read = read_buf[0];
            if read != TEST_BYTE {
                return Err(LoopbackError::UnexpectedLoopbackByte {
                    expected: TEST_BYTE,
                    actual: read,
                });
            }
        }

        // Now check sending and reading a whole message.
        {
            let mut read_buffer = [0_u8; TEST_MESSAGE.len()];
            // Tests on real hardware showed that there can be a short delay
            // until we can read the data. Therefore, we use the blocking
            // API rather than `receive_bytes()`.
            if self.fifo_enabled {
                self.send_bytes_exact(&TEST_MESSAGE);
                self.receive_bytes_exact(&mut read_buffer);
            } else {
                // Without FIFO, the receiver holds only one byte.
                for (byte, read) in TEST_MESSAGE.iter().zip(&mut read_buffer) {
                    self.send_bytes_exact(core::slice::from_ref(byte));
                    self.receive_bytes_exact(core::slice::from_mut(read));
                }
            }

            if read_buffer != TEST_MESSAGE {
                return Err(LoopbackError::UnexpectedLoopbackMsg {
                    expected: TEST_MESSAGE,
                    actual: read_buffer,
                });
            }
        }

        Ok(())
    }

    /// Performs some checks to see if the UART is connected to a physical
    /// device and **can receive data from us**.
    ///
    /// This function is supposed to be called before transmitting or receiving
    /// data. Once this check succeeds, the connection is established and ready.
    /// A [`InterruptType::ModemStatus`] may indicate that this check needs to
    /// be performed again.
    ///
    /// # Hints for Real Hardware
    ///
    /// Please note that some cables (especially when a Null modem is included)
    /// never raise the CD or even DSR line. So even if this checks fails,
    /// connections might work.
    ///
    /// [`InterruptType::ModemStatus`]: crate::spec::registers::InterruptType::ModemStatus
    pub fn check_connected(&mut self) -> Result<(), RemoteReadyToReceiveError> {
        let msr = self.read_msr();
        // DSR reflects the remote's MCR::DTR. Not asserted means the remote
        // is absent, unpowered, or uninitialized.
        if !msr.contains(MSR::DSR) {
            return Err(RemoteReadyToReceiveError::NoRemoteConnectedNoDSR);
        }

        /* This doesn't work on real hardware (in my case). Probably, checking
           DSR is sufficient! Some research also tells to just check DSR, at
           least for point-to-point connections in Null-modem mode.
        // CD is asserted by our local modem upon detecting a valid carrier.
        // In null-modem wiring, CD is typically looped from the remote's DTR.
        // Not asserted means the line is not live or no carrier has been
        // established.
        if !msr.contains(MSR::CD) {
            return Err(RemoteReadyToReceiveError::NoRemoteConnectedNoCD);
        }*/

        // Did remote set/assert MCR::RTS?
        if !msr.contains(MSR::CTS) {
            return Err(RemoteReadyToReceiveError::RemoteNotClearToSend);
        }
        Ok(())
    }

    /// Checks if there is at least one pending byte on the device that can be
    /// read.
    ///
    /// Please note that it is not required to call this before any of the
    /// receive-methods, as all of them perform this check also internally
    /// already.
    ///
    /// This differs from [`Self::check_connected`] as it only checks the
    /// internal in-buffer without checking for an established connection.
    pub fn ready_to_receive(&mut self) -> Result<(), ByteReceiveError> {
        let lsr = self.read_lsr();

        if !lsr.contains(LSR::DATA_READY) {
            return Err(ByteReceiveError);
        }

        Ok(())
    }

    /// Determines if data can be sent.
    ///
    /// Please note that it is not required to call this before any of the
    /// send-methods, as all of them perform this check also internally
    /// already.
    ///
    /// This differs from [`Self::check_connected`] as it only checks if further
    /// data can be written (e.g., internal FIFO is empty) without checking for
    /// an established connection.
    pub fn ready_to_send(&mut self) -> Result<(), ByteSendError> {
        let lsr = self.read_lsr();

        // In FIFO mode, this bit is set when the transmitter’s FIFO is
        // completely empty, being 0 if there is at least one byte in the
        // FIFO waiting to be passed to the TSR for transmission. In Non-FIFO
        // mode we must return on error to prevent data corruption in THR.
        if !lsr.contains(LSR::THR_EMPTY) {
            return Err(ByteSendError::NoCapacity);
        }

        if self.config.check_cts_before_sending {
            // The CTS line is meaningless when in loopback mode.
            let mcr = self.mcr();
            if !mcr.contains(MCR::LOOP_BACK) {
                let msr = self.read_msr();

                if !msr.contains(MSR::CTS) {
                    return Err(ByteSendError::RemoteNotClearToSend);
                }
            }
        }

        Ok(())
    }

    /* ----- User I/O ------------------------------------------------------- */

    /// Tries to read a raw byte from the device.
    ///
    /// This will receive whatever a remote has sent to us.
    pub fn try_receive_byte(&mut self) -> Result<u8, ByteReceiveError> {
        self.ready_to_receive()?;

        // SAFETY: We operate on valid register addresses.
        let byte = unsafe { self.backend.read(offsets::DATA as u8) };

        Ok(byte)
    }

    /// Tries to write a raw byte to the device.
    ///
    /// This will be transmitted to the remote.
    #[inline]
    pub fn try_send_byte(&mut self, byte: u8) -> Result<(), ByteSendError> {
        // bytes are typically written in chunks for higher performance,
        // therefore `send_bytes()` is our base here.
        match self.send_bytes(&[byte]) {
            0 => Err(ByteSendError::NoCapacity),
            _ => Ok(()),
        }
    }

    /// Reads bytes from the device into the provided buffer.
    ///
    /// Returns the number of bytes actually read, which may be less than
    /// `buffer.len()` if fewer bytes are available. Returns `0` if no data is
    /// currently available.
    ///
    /// Call repeatedly with a shifted buffer slice to receive all expected data.
    pub fn receive_bytes(&mut self, buffer: &mut [u8]) -> usize {
        buffer
            .iter_mut()
            .map_while(|slot: &mut u8| {
                self.try_receive_byte().ok().map(|byte| {
                    *slot = byte;
                })
            })
            .count()
    }

    /// Sends bytes to the remote without blocking.
    ///
    /// Returns the number of bytes actually written: `0` if no data can
    /// currently be written, `1` in non-FIFO mode, or up to [`FIFO_SIZE`]
    /// in FIFO mode.
    ///
    /// Call repeatedly with a shifted buffer slice to send all data.
    pub fn send_bytes(&mut self, buffer: &[u8]) -> usize {
        if buffer.is_empty() {
            return 0;
        }

        if self.ready_to_send().is_err() {
            return 0;
        }

        let bytes = if self.fifo_enabled {
            let max_index = cmp::min(FIFO_SIZE, buffer.len());
            &buffer[..max_index]
        } else {
            &buffer[..1]
        };

        // Spec: According to spec, it is fine to send multiple bytes in a row
        // in FIFO mode to the data register (THR).
        for &byte in bytes {
            // SAFETY: We operate on valid register addresses.
            unsafe {
                self.backend.write(offsets::DATA as u8, byte);
            }
        }

        bytes.len()
    }

    /// Similar to [`Self::receive_bytes`] but loops until enough bytes were
    /// read to fully fill the buffer.
    ///
    /// Beware that this can spin indefinitely.
    pub fn receive_bytes_exact(&mut self, buffer: &mut [u8]) {
        for slot in buffer {
            // Loop until we can fill the slot.
            loop {
                if let Ok(byte) = self.try_receive_byte() {
                    *slot = byte;
                    break;
                } else {
                    hint::spin_loop()
                }
            }
        }
    }

    /// Similar to [`Self::send_bytes`] but loops until all bytes were
    /// written entirely to the remote.
    ///
    /// Beware that this can spin indefinitely.
    pub fn send_bytes_exact(&mut self, bytes: &[u8]) {
        let mut remaining_bytes = bytes;
        while !remaining_bytes.is_empty() {
            let n = self.send_bytes(remaining_bytes);
            remaining_bytes = &remaining_bytes[n..];

            if n > 0 {
                continue;
            } else {
                hint::spin_loop()
            }
        }
    }

    /* ----- Interrupts ----------------------------------------------------- */

    /// Enables the given interrupts in addition to the enabled ones.
    ///
    /// Enabling [`IER::THR_EMPTY`] doesn't raise an interrupt on all devices.
    /// To start interrupt-driven transmission, send the first bytes directly.
    ///
    /// This also updates the interrupts in [`Self::config`].
    pub fn enable_interrupts(&mut self, interrupts: IER) {
        let ier = self.ier() | interrupts;
        self.config.interrupts = ier;
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::IER as u8, ier.bits());
        }
    }

    /// Disables the given interrupts and keeps the other enabled ones.
    ///
    /// This also updates the interrupts in [`Self::config`].
    pub fn disable_interrupts(&mut self, interrupts: IER) {
        let ier = self.ier() - interrupts;
        self.config.interrupts = ier;
        // SAFETY: We operate on valid register addresses.
        unsafe {
            self.backend.write(offsets::IER as u8, ier.bits());
        }
    }

    /* ----- Typed Register Getters ----------------------------------------- */

    /// Fetches the current value from the [`IER`].
    pub fn ier(&mut self) -> IER {
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::IER as u8) };
        IER::from_bits_retain(val)
    }

    /// Fetches the current value from the [`ISR`].
    ///
    /// # Side Effects
    ///
    /// Reading the [`ISR`] clears a pending transmitter holding register empty
    /// interrupt if it is the interrupt currently indicated by the [`ISR`].
    /// This does not clear the corresponding [`LSR::THR_EMPTY`] status flag.
    pub fn isr(&mut self) -> ISR {
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::ISR as u8) };
        ISR::from_bits_retain(val)
    }

    /// Fetches the current value from the [`LCR`].
    pub fn lcr(&mut self) -> LCR {
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::LCR as u8) };
        LCR::from_bits_retain(val)
    }

    /// Fetches the current value from the [`MCR`].
    pub fn mcr(&mut self) -> MCR {
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::MCR as u8) };
        MCR::from_bits_retain(val)
    }

    /// Fetches the current value from the [`LSR`].
    ///
    /// The value also contains the error flags that the driver observed in its
    /// internal reads since the last call or [`Self::init`], e.g., when
    /// sending, but couldn't report.
    ///
    /// # Side Effects
    ///
    /// Reading the [`LSR`] clears a pending receiver line status interrupt.
    /// It also clears the [`LSR::OVERRUN_ERROR`], [`LSR::PARITY_ERROR`],
    /// [`LSR::FRAMING_ERROR`], and [`LSR::BREAK_INTERRUPT`] status flags,
    /// including the ones observed earlier. Hence, the next call only reports
    /// them if they occur again.
    pub fn lsr(&mut self) -> LSR {
        let lsr = self.read_lsr() | self.lsr_saved;
        self.lsr_saved = LSR::empty();
        lsr
    }

    /// Reads the [`LSR`] and saves its error flags for [`Self::lsr`], as the
    /// read clears them.
    fn read_lsr(&mut self) -> LSR {
        const ERROR_FLAGS: LSR = LSR::OVERRUN_ERROR
            .union(LSR::PARITY_ERROR)
            .union(LSR::FRAMING_ERROR)
            .union(LSR::BREAK_INTERRUPT);
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::LSR as u8) };
        let lsr = LSR::from_bits_retain(val);
        self.lsr_saved |= lsr & ERROR_FLAGS;
        lsr
    }

    /// Fetches the current value from the [`MSR`].
    ///
    /// The value also contains the modem status change indicators that the
    /// driver observed in its internal reads since the last call or
    /// [`Self::init`], e.g., when checking CTS before sending, but couldn't
    /// report.
    ///
    /// # Side Effects
    ///
    /// Reading the [`MSR`] clears a pending modem status interrupt and clears
    /// the modem status change indicators in bits 0 through 3, including the
    /// ones observed earlier. Hence, the next call only reports changes that
    /// happen after this call.
    pub fn msr(&mut self) -> MSR {
        let msr = self.read_msr() | self.msr_saved;
        self.msr_saved = MSR::empty();
        msr
    }

    /// Reads the [`MSR`] and saves its change indicators for [`Self::msr`],
    /// as the read clears them.
    fn read_msr(&mut self) -> MSR {
        const CHANGE_INDICATORS: MSR = MSR::DELTA_CTS
            .union(MSR::DELTA_DSR)
            .union(MSR::TRAILING_EDGE_RI)
            .union(MSR::DELTA_CD);
        // SAFETY: We operate on valid register addresses.
        let val = unsafe { self.backend.read(offsets::MSR as u8) };
        let msr = MSR::from_bits_retain(val);
        self.msr_saved |= msr & CHANGE_INDICATORS;
        msr
    }

    /// Fetches the current value from the [`SPR`].
    pub fn spr(&mut self) -> SPR {
        // SAFETY: We operate on valid register addresses.
        unsafe { self.backend.read(offsets::SPR as u8) }
    }

    /// Fetches the current values from the [`DLL`] and [`DLM`].
    ///
    /// # Caution
    ///
    /// This may be critical as it will temporarily set the DLAB bit which may
    /// hinder or negatively influence normal operation.
    pub fn dll_dlm(&mut self) -> (DLL, DLM) {
        let old_lcr = self.lcr();
        // SAFETY: We operate on valid register addresses.
        unsafe {
            // Set DLAB:
            self.backend
                .write(offsets::LCR as u8, (old_lcr | LCR::DLAB).bits());

            let dll = self.backend.read(offsets::DLL as u8);
            let dlm = self.backend.read(offsets::DLM as u8);
            // Clear DLAB:
            self.backend.write(offsets::LCR as u8, old_lcr.bits());
            (dll, dlm)
        }
    }

    /// Configures the [`FCR`] from the currently active [`Config`].
    ///
    /// It will always flush all FIFO queues (RX and TX) but activate the FIFO
    /// only if it is configured and the hardware implements it.
    ///
    /// # Safety
    ///
    /// This will reset the send and receive FIFOs, so data loss is possible.
    /// Call this only before setting up an actual connection.
    unsafe fn configure_fcr(&mut self) {
        // Set fifo control register.
        // SAFETY: We operate on valid register addresses.
        unsafe {
            let mut fcr = FCR::from_bits_retain(0);
            if self.config.fifo_trigger_level.is_some() {
                fcr |= FCR::FIFO_ENABLE;
            }
            fcr |= FCR::RX_FIFO_RESET;
            fcr |= FCR::TX_FIFO_RESET;
            // don't set DMA mode
            if let Some(level) = self.config.fifo_trigger_level {
                fcr = fcr.set_fifo_trigger_level(level);
            }

            self.backend.write(offsets::FCR as u8, fcr.bits());
        }

        // Check that the FIFOs are really enabled in hw. A 16450 has none.
        self.fifo_enabled = self.config.fifo_trigger_level.is_some() && self.isr().fifo_enabled();
    }

    /* ----- Misc ----------------------------------------------------------- */

    /// Returns the active config: the one from the last call to [`Self::init`],
    /// with the interrupts updated by [`Self::enable_interrupts`] and
    /// [`Self::disable_interrupts`].
    ///
    /// To get the values that are currently in the registers, consider using
    /// [`Self::config_register_dump`].
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// Returns true if the FIFO is enabled and implemented in hardware.
    #[must_use]
    pub const fn fifo_enabled(&self) -> bool {
        self.fifo_enabled
    }

    /// Returns the backend.
    pub const fn backend(&self) -> &B {
        &self.backend
    }

    /// Returns the backend mutably.
    ///
    /// This gives raw access to the device registers via [`Backend::read`] and
    /// [`Backend::write`], bypassing the driver. This is discouraged; prefer
    /// the methods of [`Uart16550`]. Raw register accesses can change the
    /// device state without the driver knowing, e.g., so that it no longer
    /// matches the config from [`Self::init`]. After changing the device
    /// configuration this way, call [`Self::init`] again with a matching
    /// [`Config`]. Otherwise, the driver keeps working with its stored config.
    pub const fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    /// Queries the device and returns a [`ConfigRegisterDump`].
    ///
    /// # Side Effects
    ///
    /// Reading the registers has side effects:
    /// - Reading the [`ISR`] acknowledges a pending
    ///   [`InterruptType::TransmitterHoldingRegisterEmpty`] interrupt.
    /// - Reading the [`LSR`] and [`MSR`] clears their error flags and change
    ///   indicators in the hardware. The driver keeps them for [`Self::lsr`]
    ///   and [`Self::msr`], and the dump contains them as well.
    /// - Reading [`DLL`] and [`DLM`] requires setting the DLAB bit in the
    ///   [`LCR`]. The original [`LCR`] is restored afterwards.
    ///
    /// [`InterruptType::TransmitterHoldingRegisterEmpty`]: crate::spec::registers::InterruptType::TransmitterHoldingRegisterEmpty
    pub fn config_register_dump(&mut self) -> ConfigRegisterDump {
        let (dll, dlm) = self.dll_dlm();
        ConfigRegisterDump {
            ier: self.ier(),
            isr: self.isr(),
            lcr: self.lcr(),
            mcr: self.mcr(),
            lsr: self.read_lsr() | self.lsr_saved,
            msr: self.read_msr() | self.msr_saved,
            spr: self.spr(),
            dll,
            dlm,
        }
    }
}

/// A dump of all (readable) config registers of [`Uart16550`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ConfigRegisterDump {
    /// The current [`IER`].
    pub ier: IER,
    /// The current [`ISR`].
    pub isr: ISR,
    /// The current [`LCR`].
    pub lcr: LCR,
    /// The current [`MCR`].
    pub mcr: MCR,
    /// The current [`LSR`].
    pub lsr: LSR,
    /// The current [`MSR`].
    pub msr: MSR,
    /// The current [`SPR`].
    pub spr: SPR,
    /// The current [`DLL`].
    pub dll: DLL,
    /// The current [`DLM`].
    pub dlm: DLM,
}

impl ConfigRegisterDump {
    /// Returns the effective divisor.
    ///
    /// Using [`calc_baud_rate`], you can calculate the effective baud rate. You
    /// can also use [`Self::baud_rate()`].
    #[must_use]
    pub const fn divisor(&self) -> u16 {
        let dll = self.dll as u16;
        let dlm = self.dlm as u16;
        (dlm << 8) | dll
    }

    /// Returns the effective [`BaudRate`], rounded to the nearest integer, or
    /// `None` if the divisor is `0` (still unprogrammed).
    ///
    /// See [`calc_baud_rate`].
    #[must_use]
    pub fn baud_rate(&self, config: &Config) -> Option<BaudRate> {
        let divisor = self.divisor();
        // A master reset of the 16550 doesn't initialize the divisor, so it can
        // be `0` if nobody programmed it.
        if divisor == 0 {
            return None;
        }
        let baud_rate = calc_baud_rate(config.frequency, u32::from(divisor));
        Some(BaudRate::from_integer(baud_rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr;

    #[test]
    fn constructors() {
        // SAFETY: We just test the constructor but do not access the device.
        #[cfg(any(target_arch = "x86", target_arch = "x86_64", doc))]
        unsafe {
            assert2::assert!(let Ok(_) = Uart16550::new_port(0x3f8));
            assert2::assert!(let Ok(_) = Uart16550::new_port(u16::MAX - NUM_REGISTERS as u16));
            assert2::assert!(let Ok(_) = Uart16550::new_port(u16::MAX - 7));
            assert2::assert!(let Err(InvalidAddressError::InvalidBaseAddress(0xfff9)) = Uart16550::new_port(u16::MAX - 6));
            assert2::assert!(let Err(InvalidAddressError::InvalidBaseAddress(0xffff)) = Uart16550::new_port(u16::MAX));
        }

        // SAFETY: We just test the constructor but do not access the device.
        unsafe {
            let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
            let mmio_address = NonNull::new(mmio_address).unwrap();

            assert2::assert!(let Ok(_) = Uart16550::new_mmio(mmio_address, 1));
            assert2::assert!(let Ok(_) = Uart16550::new_mmio(mmio_address, 2));
            assert2::assert!(let Ok(_) = Uart16550::new_mmio(mmio_address, 4));
            assert2::assert!(let Ok(_) = Uart16550::new_mmio(mmio_address, 8));

            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(0)) =
                    Uart16550::new_mmio(mmio_address, 0)
            );
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(3)) =
                    Uart16550::new_mmio(mmio_address, 3)
            );
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(5)) =
                    Uart16550::new_mmio(mmio_address, 5)
            );
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(6)) =
                    Uart16550::new_mmio(mmio_address, 6)
            );
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(7)) =
                    Uart16550::new_mmio(mmio_address, 7)
            );
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(9)) =
                    Uart16550::new_mmio(mmio_address, 9)
            );
        }

        // SAFETY: We just test the constructor but do not access the device.
        unsafe {
            let address = NonZeroUsize::new(0x1000).unwrap();
            assert2::assert!(let Ok(_) = Uart16550::new_mmio_from_address(address, 4));
            assert2::assert!(
                let Err(InvalidAddressError::InvalidStride(3)) =
                    Uart16550::new_mmio_from_address(address, 3)
            );

            let last_valid = NonZeroUsize::new(usize::MAX - 7 * 4).unwrap();
            assert2::assert!(let Ok(_) = Uart16550::new_mmio_from_address(last_valid, 4));
            let first_invalid = last_valid.checked_add(1).unwrap();
            assert2::assert!(
                let Err(InvalidAddressError::InvalidBaseAddress(address)) =
                    Uart16550::new_mmio_from_address(first_invalid, 4)
            );
            assert_eq!(address, first_invalid.get());
        }
    }

    #[test]
    fn backend_accessors() {
        let mmio_address = ptr::with_exposed_provenance_mut::<u8>(0x1000);
        let mmio_address = NonNull::new(mmio_address).unwrap();
        // SAFETY: We just test the accessors but do not access the device.
        let mut uart = unsafe { Uart16550::new_mmio(mmio_address, 4) }.unwrap();
        assert_eq!(uart.backend().base(), mmio_address);
        assert_eq!(uart.backend_mut().base(), mmio_address);
        assert_eq!(uart.backend_mut().stride().get(), 4);
    }

    #[test]
    fn is_send() {
        fn accept<T: Send>() {}

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        accept::<Uart16550<PioBackend>>();
        accept::<Uart16550<MmioBackend>>();

        // TODO: add test that the type is not Sync?
    }

    #[test]
    fn mmio_dummy() {
        let config = Config {
            baud_rate: BaudRate::Baud38400,
            ..Default::default()
        };

        // stride = 1
        {
            const STRIDE: usize = 1;
            let mut memory = [0_u8; NUM_REGISTERS * STRIDE];

            // Unblock init()
            memory[offsets::LSR] = LSR::TRANSMITTER_EMPTY.bits();

            let mmio_address = NonNull::new(memory.as_mut_ptr()).unwrap();

            // SAFETY: We are operating on valid memory.
            let mut uart = unsafe { Uart16550::new_mmio(mmio_address, STRIDE as u8) }
                .expect("should be able to create the dummy MMIO");

            uart.init(config.clone())
                .expect("should be able to initialize the dummy MMIO");

            let divisor = uart.config_register_dump().divisor();
            // DLM is same as IER and was overwritten => only look at DLM.
            let divisor = divisor & 0xff;
            assert2::check!(divisor == 3);
        }

        // stride = 4
        {
            const STRIDE: usize = 4;
            let mut memory = [0_u8; NUM_REGISTERS * STRIDE];

            // Unblock init()
            memory[offsets::LSR * STRIDE] = LSR::TRANSMITTER_EMPTY.bits();

            let mmio_address = NonNull::new(memory.as_mut_ptr()).unwrap();

            // SAFETY: We are operating on valid memory.
            let mut uart = unsafe { Uart16550::new_mmio(mmio_address, STRIDE as u8) }
                .expect("should be able to create the dummy MMIO");

            uart.init(config)
                .expect("should be able to initialize the dummy MMIO");

            let divisor = uart.config_register_dump().divisor();
            // DLM is the same as IER and was overwritten => only look at DLM.
            let divisor = divisor & 0xff;
            assert2::check!(divisor == 3);
        }
    }

    #[test]
    fn dump_baud_rate_of_unprogrammed_divisor() {
        let dump = ConfigRegisterDump::default();
        assert2::check!(dump.baud_rate(&Config::default()) == None);
    }

    /// Firmware may have programmed a divisor that doesn't divide the clock
    /// exactly, e.g., Linux with the 100 MHz clock of QEMU's LoongArch `virt`.
    #[test]
    fn dump_baud_rate_of_inexact_divisor() {
        let dump = ConfigRegisterDump {
            dll: 54,
            ..Default::default()
        };
        let config = Config {
            frequency: 100_000_000,
            ..Default::default()
        };
        // 100 MHz / (16 * 54) = 115740.74 baud
        assert2::check!(dump.baud_rate(&config) == Some(BaudRate::Custom(115741)));
    }
}
