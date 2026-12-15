# AetherOS 76

An experimental bare-metal kernel for AArch64, written in Rust (no_std).
It boots on QEMU's virt machine (Cortex-A57) and gives you an interactive
shell over the serial port.

**Status: educational prototype.** Not a production operating system, and not security-audited.

## What works today

- Bare-metal boot on AArch64 with a custom linker script (load address 0x40000000)
- Exception vector table in VBAR_EL1, with ESR_EL1 decoding
- svc #0 trapped and counted
- PL011 UART driver (QEMU virt, 0x0900_0000)
- Simple bump allocator (never frees memory)
- Uptime from the ARM generic timer
- MMU enabled (coarse identity map); reading unmapped memory raises a data abort (EC 0x25), tested by the mmutest command
- Timer interrupts (GICv2 + ARM generic timer, ~100 Hz) with an interrupt-driven sleep command
- Preemptive scheduling demo (schedtest): two user programs switched by the timer interrupt, with full register save/restore
- Real EL0 user programs (runuser hello, badmem, badptr) with write/exit/uptime syscalls; kernel memory is not accessible from EL0 and syscall pointers are validated
- Interactive serial shell (help, ping, sysinfo, svc, triggersvc, audit, clear)

## Placeholders (display-only, not implemented)

Shell commands marked [PLACEHOLDER] print hard-coded values or increment demo
counters: dimmem, intent, mutate, crypto, compositor, interstellar, shield,
scanshield, ai, predict, apps, gui, sched, yield, netstatus, storage, theme.

There is no real cryptography, no AI model, no network or storage driver,
no real scheduler, and memory isolation between programs does not exist yet.

## Roadmap

- [x] Rename placeholder code to match reality (shell command names are kept)
- [x] MMU enabled with fault test (next: per-program page tables)
- [x] Run a real program in EL0 (next: ELF loader, one address space per program)
- [x] Timer interrupts and real context switching (demo with two EL0 programs)
- [ ] Vetted cryptography library instead of placeholders
- [ ] Heap allocator that can free memory

## Build and run

On a normal computer:

    rustup target add aarch64-unknown-none
    cargo build --release --target aarch64-unknown-none

On Termux (no rustup):

    RUSTC_BOOTSTRAP=1 cargo build --release --target aarch64-unknown-none \
      -Z build-std=core,alloc -Z build-std-features=compiler-builtins-mem

Run:

    qemu-system-aarch64 -M virt -cpu cortex-a57 -nographic \
      -kernel target/aarch64-unknown-none/release/aether_os_76

Type help at the prompt. Exit QEMU with Ctrl+A, then X.

## License

Not chosen yet.
