#![no_std]
#![no_main]

extern crate alloc;

use core::arch::global_asm;
use core::panic::PanicInfo;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::format;

global_asm!(
    ".global _start",
    ".global _vector_table",
    "_start:",
    "ldr x0, =_stack_top",
    "mov sp, x0",

    // enable FP/SIMD (CPACR_EL1.FPEN = 3)
    "mov x0, #0x300000",
    "msr cpacr_el1, x0",

    // install the exception vector table
    "ldr x0, =_vector_table",
    "msr vbar_el1, x0",

    "bl kernel_main",
    "b .Lhang",

    // Trap frame layout (272 bytes): x0-x30 at 0..240, ELR at 248, SPSR at 256, SP_EL0 at 264
    ".macro SAVE_CTX",
    "sub sp, sp, #272",
    "stp x0, x1, [sp, #0]",
    "stp x2, x3, [sp, #16]",
    "stp x4, x5, [sp, #32]",
    "stp x6, x7, [sp, #48]",
    "stp x8, x9, [sp, #64]",
    "stp x10, x11, [sp, #80]",
    "stp x12, x13, [sp, #96]",
    "stp x14, x15, [sp, #112]",
    "stp x16, x17, [sp, #128]",
    "stp x18, x19, [sp, #144]",
    "stp x20, x21, [sp, #160]",
    "stp x22, x23, [sp, #176]",
    "stp x24, x25, [sp, #192]",
    "stp x26, x27, [sp, #208]",
    "stp x28, x29, [sp, #224]",
    "str x30, [sp, #240]",
    "mrs x21, elr_el1",
    "mrs x22, spsr_el1",
    "mrs x23, sp_el0",
    "stp x21, x22, [sp, #248]",
    "str x23, [sp, #264]",
    ".endm",

    ".macro RESTORE_CTX",
    "ldp x21, x22, [sp, #248]",
    "ldr x23, [sp, #264]",
    "msr elr_el1, x21",
    "msr spsr_el1, x22",
    "msr sp_el0, x23",
    "ldp x0, x1, [sp, #0]",
    "ldp x2, x3, [sp, #16]",
    "ldp x4, x5, [sp, #32]",
    "ldp x6, x7, [sp, #48]",
    "ldp x8, x9, [sp, #64]",
    "ldp x10, x11, [sp, #80]",
    "ldp x12, x13, [sp, #96]",
    "ldp x14, x15, [sp, #112]",
    "ldp x16, x17, [sp, #128]",
    "ldp x18, x19, [sp, #144]",
    "ldp x20, x21, [sp, #160]",
    "ldp x22, x23, [sp, #176]",
    "ldp x24, x25, [sp, #192]",
    "ldp x26, x27, [sp, #208]",
    "ldp x28, x29, [sp, #224]",
    "ldr x30, [sp, #240]",
    "add sp, sp, #272",
    ".endm",

    ".align 11",
    "_vector_table:",
    // Current EL with SP0
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    // Current EL with SPx
    ".align 7", "b .Lel1_sync",
    ".align 7", "b .Lel1_irq",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    // Lower EL using AArch64 (EL0 programs)
    ".align 7", "b .Lel0_sync",
    ".align 7", "b .Lel0_irq",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    // Lower EL using AArch32 (unsupported)
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",
    ".align 7", "b .Lhang",

    ".Lhang:",
    "wfe",
    "b .Lhang",

    ".Lel1_sync:",
    "SAVE_CTX",
    "mov x0, sp",
    "bl handle_sync_exception",
    "RESTORE_CTX",
    "eret",

    ".Lel1_irq:",
    "SAVE_CTX",
    "mov x0, sp",
    "bl handle_irq_exception",
    "RESTORE_CTX",
    "eret",

    ".Lel0_sync:",
    "SAVE_CTX",
    "mov x0, sp",
    "bl handle_lower_el_sync",
    "RESTORE_CTX",
    "eret",

    ".Lel0_irq:",
    "SAVE_CTX",
    "mov x0, sp",
    "bl handle_irq_exception",
    "RESTORE_CTX",
    "eret"
);

// Enter EL0: x0 = entry address, x1 = user stack pointer. Returns the code given to leave_user.
global_asm!(
    ".global enter_user",
    ".global leave_user",
    "enter_user:",
    "sub sp, sp, #96",
    "stp x19, x20, [sp, #0]",
    "stp x21, x22, [sp, #16]",
    "stp x23, x24, [sp, #32]",
    "stp x25, x26, [sp, #48]",
    "stp x27, x28, [sp, #64]",
    "stp x29, x30, [sp, #80]",
    "mov x2, sp",
    "adrp x3, USER_RETURN_SP",
    "add x3, x3, :lo12:USER_RETURN_SP",
    "str x2, [x3]",
    "msr sp_el0, x1",
    "msr elr_el1, x0",
    "msr spsr_el1, xzr",
    "eret",

    // Leave EL0 for good (program exit or fault): x0 = return code
    "leave_user:",
    "adrp x3, USER_RETURN_SP",
    "add x3, x3, :lo12:USER_RETURN_SP",
    "ldr x2, [x3]",
    "mov sp, x2",
    "ldp x19, x20, [sp, #0]",
    "ldp x21, x22, [sp, #16]",
    "ldp x23, x24, [sp, #32]",
    "ldp x25, x26, [sp, #48]",
    "ldp x27, x28, [sp, #64]",
    "ldp x29, x30, [sp, #80]",
    "add sp, sp, #96",
    "ret"
);

// Start the scheduler demo: x0 = pointer to the first task's saved TrapFrame.
// Saves the kernel context like enter_user (leave_user returns to the caller), then restores the frame and erets to EL0.
global_asm!(
    ".global enter_sched",
    "enter_sched:",
    "sub sp, sp, #96",
    "stp x19, x20, [sp, #0]",
    "stp x21, x22, [sp, #16]",
    "stp x23, x24, [sp, #32]",
    "stp x25, x26, [sp, #48]",
    "stp x27, x28, [sp, #64]",
    "stp x29, x30, [sp, #80]",
    "mov x2, sp",
    "adrp x3, USER_RETURN_SP",
    "add x3, x3, :lo12:USER_RETURN_SP",
    "str x2, [x3]",
    "mov x30, x0",
    "ldp x21, x22, [x30, #248]",
    "ldr x23, [x30, #264]",
    "msr elr_el1, x21",
    "msr spsr_el1, x22",
    "msr sp_el0, x23",
    "ldp x0, x1, [x30, #0]",
    "ldp x2, x3, [x30, #16]",
    "ldp x4, x5, [x30, #32]",
    "ldp x6, x7, [x30, #48]",
    "ldp x8, x9, [x30, #64]",
    "ldp x10, x11, [x30, #80]",
    "ldp x12, x13, [x30, #96]",
    "ldp x14, x15, [x30, #112]",
    "ldp x16, x17, [x30, #128]",
    "ldp x18, x19, [x30, #144]",
    "ldp x20, x21, [x30, #160]",
    "ldp x22, x23, [x30, #176]",
    "ldp x24, x25, [x30, #192]",
    "ldp x26, x27, [x30, #208]",
    "ldp x28, x29, [x30, #224]",
    "ldr x30, [x30, #240]",
    "eret"
);

// Two endless user programs. They never yield: only the timer interrupt can switch between them.
global_asm!(
    ".global user_a_start",
    ".global user_a_end",
    ".global user_b_start",
    ".global user_b_end",

    "user_a_start:",
    "4: mov x0, #65",
    "mov x8, #4",
    "svc #0",
    "mov x2, #0x30000",
    "5: sub x2, x2, #1",
    "cbnz x2, 5b",
    "b 4b",
    "user_a_end:",

    "user_b_start:",
    "6: mov x0, #66",
    "mov x8, #4",
    "svc #0",
    "mov x2, #0x30000",
    "7: sub x2, x2, #1",
    "cbnz x2, 7b",
    "b 6b",
    "user_b_end:"
);

// Tiny user programs (position independent). They are copied into the EL0 memory region and run there.
// Syscall ABI: x8 = number, x0/x1 = arguments, result in x0.  1 = write(ptr, len), 2 = exit(code), 3 = uptime
global_asm!(
    ".global user_hello_start",
    ".global user_hello_end",
    ".global user_badmem_start",
    ".global user_badmem_end",
    ".global user_badptr_start",
    ".global user_badptr_end",

    "user_hello_start:",
    "adr x0, .Lhello_msg",
    "mov x1, #28",
    "mov x8, #1",
    "svc #0",
    "mov x8, #3",
    "svc #0",
    "mov x0, #0",
    "mov x8, #2",
    "svc #0",
    "1: b 1b",
    ".Lhello_msg:",
    ".ascii \"Hello from EL0 (user mode)!\\n\"",
    "user_hello_end:",

    // tries to read kernel memory: the MMU must stop it
    "user_badmem_start:",
    "mov x0, #0x40000000",
    "ldr x1, [x0]",
    "mov x0, #0",
    "mov x8, #2",
    "svc #0",
    "2: b 2b",
    "user_badmem_end:",

    // passes a kernel address to the write syscall: the kernel must reject it
    "user_badptr_start:",
    "mov x0, #0x40000000",
    "mov x1, #16",
    "mov x8, #1",
    "svc #0",
    "mov x8, #2",
    "svc #0",
    "3: b 3b",
    "user_badptr_end:"
);

const UART0_DR: *mut u8 = 0x0900_0000 as *mut u8;
const UART0_FR: *const u32 = 0x0900_0018 as *const u32;

fn print_char(c: u8) {
    unsafe { UART0_DR.write_volatile(c); }
}

fn print_str(s: &str) {
    for byte in s.bytes() { print_char(byte); }
}

fn read_char() -> Option<u8> {
    unsafe {
        let flags = UART0_FR.read_volatile();
        if (flags & (1 << 4)) != 0 {
            None
        } else {
            Some(UART0_DR.read_volatile())
        }
    }
}

// --- Real MMU: identity map with two 1 GiB blocks (level-1 table, 4 KiB granule) ---
#[repr(C, align(4096))]
struct PageTable([u64; 512]);

static mut L1_TABLE: PageTable = PageTable([0; 512]);
static mut L2_TABLE: PageTable = PageTable([0; 512]);

#[no_mangle]
pub static mut USER_RETURN_SP: u64 = 0;

const DESC_BLOCK: u64 = 0b01;            // block descriptor at level 1
const DESC_AF: u64 = 1 << 10;            // access flag
const DESC_SH_OUTER: u64 = 0b10 << 8;
const DESC_SH_INNER: u64 = 0b11 << 8;
const DESC_ATTR_DEVICE: u64 = 0 << 2;    // MAIR index 0 = Device-nGnRnE
const DESC_ATTR_NORMAL: u64 = 1 << 2;    // MAIR index 1 = Normal write-back
const DESC_PXN: u64 = 1 << 53;
const DESC_UXN: u64 = 1 << 54;
const DESC_AP_EL0: u64 = 1 << 6;         // AP[1] = 1: EL0 may access this page

const USER_BASE: u64 = 0x4040_0000;      // 2 MiB user region
const USER_END: u64 = 0x4080_0000;
const USER2_BASE: u64 = 0x4060_0000;     // second 2 MiB user region (scheduler demo)
const USER2_STACK_TOP: u64 = 0x407F_FFF0;
const USER_STACK_TOP: u64 = 0x405F_FFF0;

fn print_hex(v: u64) {
    print_str("0x");
    let mut i = 16;
    while i > 0 {
        i -= 1;
        let d = ((v >> (i * 4)) & 0xF) as u8;
        print_char(if d < 10 { b'0' + d } else { b'a' + d - 10 });
    }
}

fn enable_mmu() {
    unsafe {
        let table = core::ptr::addr_of_mut!(L1_TABLE);
        let mut i = 0;
        while i < 512 {
            (*table).0[i] = 0;
            i += 1;
        }
        // 0x0000_0000 - 0x3FFF_FFFF : device memory (UART, GIC, virtio...), never executable
        (*table).0[0] = DESC_BLOCK | DESC_AF | DESC_ATTR_DEVICE | DESC_SH_OUTER | DESC_PXN | DESC_UXN;
        // 0x4000_0000 - 0x47FF_FFFF : RAM in 2 MiB blocks (level-2 table).
        // Kernel blocks: EL1 only, never executable from EL0. Block 2 is the EL0 user region.
        let l2 = core::ptr::addr_of_mut!(L2_TABLE);
        let mut k = 0;
        while k < 512 {
            (*l2).0[k] = 0;
            k += 1;
        }
        let mut j = 0;
        while j < 64 {
            let pa: u64 = 0x4000_0000 + (j as u64) * 0x20_0000;
            if j == 2 || j == 3 {
                (*l2).0[j] = pa | DESC_BLOCK | DESC_AF | DESC_ATTR_NORMAL | DESC_SH_INNER | DESC_AP_EL0 | DESC_PXN;
            } else {
                (*l2).0[j] = pa | DESC_BLOCK | DESC_AF | DESC_ATTR_NORMAL | DESC_SH_INNER | DESC_UXN;
            }
            j += 1;
        }
        (*table).0[1] = (l2 as usize as u64) | 0b11; // table descriptor -> level 2
        // everything else stays unmapped (invalid) and faults on access

        let ttbr: u64 = table as usize as u64;
        let mair: u64 = 0xFF00;
        let tcr: u64 = 25 | (1 << 8) | (1 << 10) | (3 << 12) | (1 << 23) | (2 << 32);
        let sctlr_bits: u64 = (1 << 0) | (1 << 2) | (1 << 12); // M, C, I

        core::arch::asm!(
            "msr mair_el1, {mair}",
            "msr tcr_el1, {tcr}",
            "msr ttbr0_el1, {ttbr}",
            "dsb sy",
            "tlbi vmalle1",
            "dsb sy",
            "isb",
            "mrs {tmp}, sctlr_el1",
            "orr {tmp}, {tmp}, {bits}",
            "msr sctlr_el1, {tmp}",
            "isb",
            mair = in(reg) mair,
            tcr = in(reg) tcr,
            ttbr = in(reg) ttbr,
            bits = in(reg) sctlr_bits,
            tmp = out(reg) _,
        );
    }
}

fn print_mmu_status() {
    let sctlr: u64;
    let ttbr0: u64;
    let tcr: u64;
    unsafe {
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr);
        core::arch::asm!("mrs {}, ttbr0_el1", out(reg) ttbr0);
        core::arch::asm!("mrs {}, tcr_el1", out(reg) tcr);
    }
    print_str("=== MMU (real registers) ===\n");
    print_str(" - SCTLR_EL1 = ");
    print_hex(sctlr);
    print_str("\n - MMU enabled (SCTLR.M): ");
    print_str(if (sctlr & 1) != 0 { "YES" } else { "NO" });
    print_str("\n - TTBR0_EL1 = ");
    print_hex(ttbr0);
    print_str("\n - TCR_EL1   = ");
    print_hex(tcr);
    print_str("\n - Map: 0x0-0x3fffffff device | 0x40000000-0x47ffffff RAM (kernel, EL1 only) | 0x40400000-0x407fffff user (EL0, two 2MiB regions) | rest unmapped\n");
}

// --- Timer interrupts: GICv2 + ARM generic physical timer (PPI 14 = INTID 30), 100 Hz ---
const GICD_BASE: usize = 0x0800_0000;
const GICC_BASE: usize = 0x0801_0000;
const TIMER_INTID: u32 = 30;

static mut TIMER_TICKS: u64 = 0;
static mut TIMER_INTERVAL: u64 = 0;
static mut IRQ_READY: bool = false;

fn mmio_read32(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

fn mmio_write32(addr: usize, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value); }
}

fn timer_ticks() -> u64 {
    unsafe { core::ptr::read_volatile(core::ptr::addr_of!(TIMER_TICKS)) }
}

fn irq_ready() -> bool {
    unsafe { core::ptr::read_volatile(core::ptr::addr_of!(IRQ_READY)) }
}

fn timer_frequency() -> u64 {
    let freq: u64;
    unsafe { core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq); }
    freq
}

fn init_timer_irq() -> bool {
    // the interrupt controller must be a GICv2 (run QEMU with -M virt,gic-version=2)
    let arch = (mmio_read32(GICD_BASE + 0xFE8) >> 4) & 0xF;
    if arch != 2 {
        print_str("[IRQ] GICv2 not found (GIC architecture revision = ");
        print_hex(arch as u64);
        print_str("). Start QEMU with -M virt,gic-version=2\n");
        return false;
    }
    mmio_write32(GICD_BASE + 0x000, 1);              // distributor on
    mmio_write32(GICC_BASE + 0x004, 0xFF);           // accept all priorities
    mmio_write32(GICC_BASE + 0x000, 1);              // CPU interface on
    mmio_write32(GICD_BASE + 0x100, 1u32 << TIMER_INTID); // enable the timer interrupt

    let interval = timer_frequency() / 100;          // 10 ms
    unsafe {
        core::ptr::write_volatile(core::ptr::addr_of_mut!(TIMER_INTERVAL), interval);
        let now: u64;
        core::arch::asm!("mrs {}, cntpct_el0", out(reg) now);
        core::arch::asm!("msr cntp_cval_el0, {0}", in(reg) now + interval);
        core::arch::asm!("msr cntp_ctl_el0, {0}", in(reg) 1u64); // enable, not masked
        core::ptr::write_volatile(core::ptr::addr_of_mut!(IRQ_READY), true);
        core::arch::asm!("msr daifclr, #2");         // unmask IRQs
    }
    true
}

// --- Preemptive scheduling demo: two EL0 programs, switched by the timer interrupt ---
const EMPTY_FRAME: TrapFrame = TrapFrame { x: [0; 31], elr: 0, spsr: 0, sp_el0: 0 };
static mut SCHED_CTX: [TrapFrame; 2] = [EMPTY_FRAME, EMPTY_FRAME];
static mut SCHED_ACTIVE: bool = false;
static mut SCHED_CURRENT: usize = 0;
static mut SCHED_SWITCHES: u64 = 0;
static mut SCHED_STOP_TICK: u64 = 0;

// Called from the timer interrupt. If a user program was interrupted, save its registers
// and put the other program's registers in the trap frame: the eret then resumes the other one.
unsafe fn sched_on_tick(frame: *mut TrapFrame) {
    if !core::ptr::read_volatile(core::ptr::addr_of!(SCHED_ACTIVE)) {
        return;
    }
    if ((*frame).spsr & 0xF) != 0 {
        return; // interrupted kernel code (EL1), not a user program
    }
    if timer_ticks() >= core::ptr::read_volatile(core::ptr::addr_of!(SCHED_STOP_TICK)) {
        core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_ACTIVE), false);
        let sw = core::ptr::read_volatile(core::ptr::addr_of!(SCHED_SWITCHES));
        let m = format!("\n[SCHED] Stopping. Context switches done by the timer interrupt: {}\n", sw);
        print_str(&m);
        leave_user(0);
    }
    let ctx = core::ptr::addr_of_mut!(SCHED_CTX);
    let cur = core::ptr::read_volatile(core::ptr::addr_of!(SCHED_CURRENT));
    (*ctx)[cur] = *frame;
    let next = 1 - cur;
    *frame = (*ctx)[next];
    core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_CURRENT), next);
    let sw = core::ptr::read_volatile(core::ptr::addr_of!(SCHED_SWITCHES));
    core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_SWITCHES), sw + 1);
}

fn load_user_blob(dest: u64, start: *const u8, end: *const u8) {
    let len = (end as usize) - (start as usize);
    unsafe {
        let mut i = 0;
        while i < len {
            core::ptr::write_volatile((dest as *mut u8).add(i), core::ptr::read_volatile(start.add(i)));
            i += 1;
        }
        let last = dest + len as u64;
        let mut a = dest & !63;
        while a < last {
            core::arch::asm!("dc cvau, {0}", in(reg) a);
            a += 64;
        }
        core::arch::asm!("dsb ish");
        let mut a = dest & !63;
        while a < last {
            core::arch::asm!("ic ivau, {0}", in(reg) a);
            a += 64;
        }
        core::arch::asm!("dsb ish", "isb");
    }
}

fn run_scheduler_demo() {
    if !irq_ready() {
        print_str("Timer interrupts are not enabled.\n");
        return;
    }
    unsafe {
        load_user_blob(USER_BASE, core::ptr::addr_of!(user_a_start), core::ptr::addr_of!(user_a_end));
        load_user_blob(USER2_BASE, core::ptr::addr_of!(user_b_start), core::ptr::addr_of!(user_b_end));
        let ctx = core::ptr::addr_of_mut!(SCHED_CTX);
        (*ctx)[0] = TrapFrame { x: [0; 31], elr: USER_BASE, spsr: 0, sp_el0: USER_STACK_TOP };
        (*ctx)[1] = TrapFrame { x: [0; 31], elr: USER2_BASE, spsr: 0, sp_el0: USER2_STACK_TOP };
        core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_CURRENT), 0);
        core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_SWITCHES), 0);
        core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_STOP_TICK), timer_ticks() + 300);
        print_str("[SCHED] Starting programs A and B in user mode for about 3 seconds.\n");
        print_str("[SCHED] Neither program ever yields; the timer interrupt switches them.\n");
        core::ptr::write_volatile(core::ptr::addr_of_mut!(SCHED_ACTIVE), true);
        let code = enter_sched(core::ptr::addr_of!((*ctx)[0]));
        core::arch::asm!("msr daifclr, #2"); // exception entry masked IRQs; unmask them again
        print_str("[SCHED] Back in the kernel. Return code = ");
        print_hex(code);
        print_str("\n");
    }
}

// --- EL0 support: trap frame, running user programs ---
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapFrame {
    pub x: [u64; 31],
    pub elr: u64,
    pub spsr: u64,
    pub sp_el0: u64,
}

#[allow(non_upper_case_globals)]
extern "C" {
    fn enter_user(entry: u64, user_sp: u64) -> u64;
    fn leave_user(code: u64) -> !;
    fn enter_sched(frame: *const TrapFrame) -> u64;
    static user_hello_start: u8;
    static user_hello_end: u8;
    static user_badmem_start: u8;
    static user_badmem_end: u8;
    static user_badptr_start: u8;
    static user_badptr_end: u8;
    static user_a_start: u8;
    static user_a_end: u8;
    static user_b_start: u8;
    static user_b_end: u8;
}

fn run_user_program(name: &str, start: *const u8, end: *const u8) {
    let len = (end as usize) - (start as usize);
    let m = format!("[EL0] Loading '{}' ({} bytes) into user memory at ", name, len);
    print_str(&m);
    print_hex(USER_BASE);
    print_str("\n");
    unsafe {
        let mut i = 0;
        while i < len {
            core::ptr::write_volatile((USER_BASE as *mut u8).add(i), core::ptr::read_volatile(start.add(i)));
            i += 1;
        }
        // make the freshly written code visible to instruction fetch
        let last = USER_BASE + len as u64;
        let mut a = USER_BASE & !63;
        while a < last {
            core::arch::asm!("dc cvau, {0}", in(reg) a);
            a += 64;
        }
        core::arch::asm!("dsb ish");
        let mut a = USER_BASE & !63;
        while a < last {
            core::arch::asm!("ic ivau, {0}", in(reg) a);
            a += 64;
        }
        core::arch::asm!("dsb ish", "isb");
        print_str("[EL0] Switching to user mode...\n");
        let code = enter_user(USER_BASE, USER_STACK_TOP);
        core::arch::asm!("msr daifclr, #2"); // exception entry masked IRQs; unmask them again
        print_str("[EL0] Back in the kernel. Return code = ");
        print_hex(code);
        print_str("\n");
    }
}

fn run_builtin_user(which: u32) {
    unsafe {
        if which == 0 {
            run_user_program("hello", core::ptr::addr_of!(user_hello_start), core::ptr::addr_of!(user_hello_end));
        } else if which == 1 {
            run_user_program("badmem", core::ptr::addr_of!(user_badmem_start), core::ptr::addr_of!(user_badmem_end));
        } else {
            run_user_program("badptr", core::ptr::addr_of!(user_badptr_start), core::ptr::addr_of!(user_badptr_end));
        }
    }
}

// --- طبقة محاكاة التفاعل العصبي وقراءة النية (2076 Neural Intent Symbiosis) ---
struct NeuralIntentState {
    symbiosis_status: String,
    intent_synchronization_rate: usize,
    predicted_thought_stream: String,
    synaptic_nodes_active: usize,
}

static mut NEURAL_INTENT: Option<NeuralIntentState> = None;

fn init_neural_intent() {
    unsafe {
        NEURAL_INTENT = Some(NeuralIntentState {
            symbiosis_status: "placeholder".to_string(),
            intent_synchronization_rate: 0,
            predicted_thought_stream: "placeholder".to_string(),
            synaptic_nodes_active: 0,
        });
    }
    log_audit("Neural_Intent", "PLACEHOLDER_INIT");
}

fn get_neural_intent_status() -> (String, usize, String, usize) {
    unsafe {
        if let Some(ref ni) = NEURAL_INTENT {
            (ni.symbiosis_status.clone(), ni.intent_synchronization_rate, ni.predicted_thought_stream.clone(), ni.synaptic_nodes_active)
        } else {
            ("Uninitialized".to_string(), 0, "None".to_string(), 0)
        }
    }
}

// --- طبقة إدارة الذاكرة البعدية والفضائية (2076 Dimensional Memory Management) ---
struct DimensionalMemoryState {
    dimension_layer: String,
    active_portals: usize,
    shadow_sandboxes: usize,
    dimensional_entropy: String,
}

static mut DIMENSIONAL_MEMORY: Option<DimensionalMemoryState> = None;

fn init_dimensional_memory() {
    unsafe {
        DIMENSIONAL_MEMORY = Some(DimensionalMemoryState {
            dimension_layer: "placeholder".to_string(),
            active_portals: 0,
            shadow_sandboxes: 0,
            dimensional_entropy: "placeholder".to_string(),
        });
    }
    log_audit("Dimensional_Memory", "PLACEHOLDER_INIT");
}

fn shift_dimensional_memory() -> (String, usize, usize, String) {
    unsafe {
        if let Some(ref mut dm) = DIMENSIONAL_MEMORY {
            dm.active_portals += 1;
            return (dm.dimension_layer.clone(), dm.active_portals, dm.shadow_sandboxes, dm.dimensional_entropy.clone());
        }
    }
    ("Inactive".to_string(), 0, 0, "Unknown".to_string())
}

// --- طبقة التشفير المتشابك كمّياً (2076 Quantum Entanglement Cryptography) ---
struct QuantumCryptoState {
    crypto_protocol: String,
    entanglement_key_hash: String,
    security_entropy_bits: usize,
    active_tunnels: usize,
}

static mut QUANTUM_CRYPTO: Option<QuantumCryptoState> = None;

fn init_quantum_crypto() {
    unsafe {
        QUANTUM_CRYPTO = Some(QuantumCryptoState {
            crypto_protocol: "NONE (no real cryptography)".to_string(),
            entanglement_key_hash: "0x7F9A2B4C88E1093A (fake constant)".to_string(),
            security_entropy_bits: 0,
            active_tunnels: 0,
        });
    }
    log_audit("Quantum_Crypto", "PLACEHOLDER_INIT");
}

fn get_quantum_crypto_status() -> (String, String, usize, usize) {
    unsafe {
        if let Some(ref qc) = QUANTUM_CRYPTO {
            (qc.crypto_protocol.clone(), qc.entanglement_key_hash.clone(), qc.security_entropy_bits, qc.active_tunnels)
        } else {
            ("Uninitialized".to_string(), "None".to_string(), 0, 0)
        }
    }
}

// --- طبقة التصحيح والتوليد الذاتي للنواة (2076 Self-Patching JIT Engine) ---
struct SelfPatchingEngineState {
    engine_name: String,
    patches_applied: usize,
    mutation_stability: String,
    autonomous_status: String,
}

static mut SELF_PATCH_ENGINE: Option<SelfPatchingEngineState> = None;

fn init_self_patch_engine() {
    unsafe {
        SELF_PATCH_ENGINE = Some(SelfPatchingEngineState {
            engine_name: "placeholder (no JIT)".to_string(),
            patches_applied: 0,
            mutation_stability: "n/a".to_string(),
            autonomous_status: "counter only".to_string(),
        });
    }
    log_audit("Self_Patch_Engine", "PLACEHOLDER_INIT");
}

fn trigger_kernel_mutation() -> (String, usize, String, String) {
    unsafe {
        if let Some(ref mut spe) = SELF_PATCH_ENGINE {
            spe.patches_applied += 1;
            return (spe.engine_name.clone(), spe.patches_applied, spe.mutation_stability.clone(), spe.autonomous_status.clone());
        }
    }
    ("Inactive".to_string(), 0, "0%".to_string(), "Down".to_string())
}

// --- طبقة مركّب الواجهات البصرية العصبية (2076 Direct Neural Compositor) ---
struct NeuralCompositorState {
    compositor_name: String,
    spatial_refresh_hz: usize,
    active_neural_windows: usize,
    holographic_mode: String,
}

static mut NEURAL_COMPOSITOR: Option<NeuralCompositorState> = None;

fn init_neural_compositor() {
    unsafe {
        NEURAL_COMPOSITOR = Some(NeuralCompositorState {
            compositor_name: "placeholder".to_string(),
            spatial_refresh_hz: 0,
            active_neural_windows: 0,
            holographic_mode: "none".to_string(),
        });
    }
    log_audit("Neural_Compositor", "PLACEHOLDER_INIT");
}

fn get_neural_compositor_status() -> (String, usize, usize, String) {
    unsafe {
        if let Some(ref comp) = NEURAL_COMPOSITOR {
            (comp.compositor_name.clone(), comp.spatial_refresh_hz, comp.active_neural_windows, comp.holographic_mode.clone())
        } else {
            ("Uninitialized".to_string(), 0, 0, "Down".to_string())
        }
    }
}

// --- طبقة مكدس الشبكات الفضائي والكمّي (2076 Inter-Stellar Zero-Copy Net) ---
struct InterStellarNetState {
    channel_name: String,
    signal_latency_ns: usize,
    entangled_nodes: usize,
    quantum_bandwidth_tbps: usize,
}

static mut INTERSTELLAR_NET: Option<InterStellarNetState> = None;

fn init_interstellar_net() {
    unsafe {
        INTERSTELLAR_NET = Some(InterStellarNetState {
            channel_name: "placeholder (no network)".to_string(),
            signal_latency_ns: 0,
            entangled_nodes: 0,
            quantum_bandwidth_tbps: 0,
        });
    }
    log_audit("InterStellar_Net", "PLACEHOLDER_INIT");
}

fn get_interstellar_status() -> (String, usize, usize, usize) {
    unsafe {
        if let Some(ref net) = INTERSTELLAR_NET {
            (net.channel_name.clone(), net.signal_latency_ns, net.entangled_nodes, net.quantum_bandwidth_tbps)
        } else {
            ("Uninitialized".to_string(), 0, 0, 0)
        }
    }
}

// --- طبقة درع أثير الكمّي المتكيف ذاتياً (2076 Quantum Aether Shield) ---
struct QuantumShieldState {
    shield_name: String,
    threat_level: String,
    mitigated_attacks: usize,
    entanglement_sync: bool,
}

static mut QUANTUM_SHIELD: Option<QuantumShieldState> = None;

fn init_quantum_shield() {
    unsafe {
        QUANTUM_SHIELD = Some(QuantumShieldState {
            shield_name: "placeholder (no shield)".to_string(),
            threat_level: "n/a".to_string(),
            mitigated_attacks: 0,
            entanglement_sync: false,
        });
    }
    log_audit("Quantum_Shield", "PLACEHOLDER_INIT");
}

fn trigger_shield_scan() -> (String, String, usize, bool) {
    unsafe {
        if let Some(ref mut shield) = QUANTUM_SHIELD {
            shield.mitigated_attacks += 1;
            return (shield.shield_name.clone(), shield.threat_level.clone(), shield.mitigated_attacks, shield.entanglement_sync);
        }
    }
    ("Inactive".to_string(), "Unknown".to_string(), 0, false)
}

// --- طبقة الذكاء الاصطناعي السيادي في النواة (2076 Neural Coprocessor Engine) ---
struct NeuralCoprocessorState {
    neural_model_version: String,
    prediction_accuracy_percent: usize,
    inferences_processed: usize,
    adaptive_shield_status: String,
}

static mut NEURAL_COPPROCESSOR: Option<NeuralCoprocessorState> = None;

fn init_neural_coprocessor() {
    unsafe {
        NEURAL_COPPROCESSOR = Some(NeuralCoprocessorState {
            neural_model_version: "none".to_string(),
            prediction_accuracy_percent: 0,
            inferences_processed: 0,
            adaptive_shield_status: "none".to_string(),
        });
    }
    log_audit("Neural_Coprocessor", "PLACEHOLDER_INIT");
}

fn run_neural_inference(input_metric: usize) -> usize {
    unsafe {
        if let Some(ref mut nc) = NEURAL_COPPROCESSOR {
            nc.inferences_processed += 1;
            return (input_metric * 7 + 42) % 100;
        }
    }
    0
}

fn get_neural_status() -> (String, usize, usize, String) {
    unsafe {
        if let Some(ref nc) = NEURAL_COPPROCESSOR {
            (nc.neural_model_version.clone(), nc.prediction_accuracy_percent, nc.inferences_processed, nc.adaptive_shield_status.clone())
        } else {
            ("Uninitialized".to_string(), 0, 0, "Down".to_string())
        }
    }
}

// --- معالجة استثناءات العتاد وناقل نداءات النظام SVC الحقيقي ---
static mut HARDWARE_SVC_CALLS_COUNT: usize = 0;

#[no_mangle]
pub extern "C" fn handle_sync_exception(_frame: *mut TrapFrame) {
    let esr: u64;
    unsafe {
        core::arch::asm!("mrs {}, esr_el1", out(reg) esr);
    }
    let exc_class = (esr >> 26) & 0x3F;
    
    if exc_class == 0x15 { 
        unsafe { HARDWARE_SVC_CALLS_COUNT += 1; }
        log_audit("Hardware_SVC_CurrentEL", "INTERCEPTED_SUCCESS");
    } else {
        let far: u64;
        unsafe { core::arch::asm!("mrs {}, far_el1", out(reg) far); }
        print_str("\n[KERNEL EXCEPTION] Unhandled synchronous exception\n");
        print_str(" EC  = ");
        print_hex(exc_class);
        print_str("\n ESR = ");
        print_hex(esr);
        print_str("\n FAR = ");
        print_hex(far);
        print_str("\n");
        if exc_class == 0x25 {
            print_str(" Data abort at current EL (access to unmapped or forbidden memory)\n");
        }
        print_str(" Halting. Exit QEMU with Ctrl+A then X.\n");
        loop {}
    }
}

#[no_mangle]
pub extern "C" fn handle_lower_el_sync(frame: *mut TrapFrame) {
    let f = unsafe { &mut *frame };
    let esr: u64;
    unsafe {
        core::arch::asm!("mrs {}, esr_el1", out(reg) esr);
    }
    let exc_class = (esr >> 26) & 0x3F;

    if exc_class == 0x15 {
        // SVC from EL0: a system call
        unsafe { HARDWARE_SVC_CALLS_COUNT += 1; }
        match f.x[8] {
            1 => {
                // write(ptr, len): the buffer must lie completely inside user memory
                let ptr = f.x[0];
                let len = f.x[1];
                let ok = match ptr.checked_add(len) {
                    Some(end) => ptr >= USER_BASE && end <= USER_END,
                    None => false,
                };
                if ok {
                    print_str("[EL0 says] ");
                    let mut i = 0;
                    while i < len {
                        let byte = unsafe { core::ptr::read_volatile((ptr + i) as *const u8) };
                        print_char(byte);
                        i += 1;
                    }
                    f.x[0] = len;
                } else {
                    print_str("[SYS_WRITE] rejected: buffer is not inside user memory\n");
                    f.x[0] = u64::MAX;
                }
            }
            2 => {
                print_str("[SYS_EXIT] user program exited, code = ");
                print_hex(f.x[0]);
                print_str("\n");
                unsafe { leave_user(f.x[0]) }
            }
            3 => {
                f.x[0] = get_uptime_seconds();
            }
            4 => {
                // putchar(c)
                print_char(f.x[0] as u8);
            }
            _ => {
                print_str("[SYSCALL] unknown syscall number\n");
                f.x[0] = u64::MAX;
            }
        }
    } else {
        // any other exception from EL0 (for example touching kernel memory): kill the program
        let far: u64;
        unsafe { core::arch::asm!("mrs {}, far_el1", out(reg) far); }
        print_str("\n[EL0 FAULT] user program caused an exception and was killed\n");
        print_str(" EC  = ");
        print_hex(exc_class);
        print_str("\n ESR = ");
        print_hex(esr);
        print_str("\n FAR = ");
        print_hex(far);
        print_str("\n ELR = ");
        print_hex(f.elr);
        print_str("\n");
        unsafe { leave_user(1) }
    }
}

fn simulate_user_space_svc_trigger() {
    unsafe {
        core::arch::asm!("svc #0");
    }
}

#[no_mangle]
pub extern "C" fn handle_irq_exception(frame: *mut TrapFrame) {
    let iar = mmio_read32(GICC_BASE + 0x0C);
    let intid = iar & 0x3FF;
    if intid == TIMER_INTID {
        unsafe {
            let t = core::ptr::read_volatile(core::ptr::addr_of!(TIMER_TICKS));
            core::ptr::write_volatile(core::ptr::addr_of_mut!(TIMER_TICKS), t + 1);
            // next deadline = previous deadline + 10 ms, so the rate does not drift
            let interval = core::ptr::read_volatile(core::ptr::addr_of!(TIMER_INTERVAL));
            let cval: u64;
            core::arch::asm!("mrs {}, cntp_cval_el0", out(reg) cval);
            core::arch::asm!("msr cntp_cval_el0, {0}", in(reg) cval + interval);
        }
        mmio_write32(GICC_BASE + 0x10, iar);
        unsafe { sched_on_tick(frame); }
    } else if intid < 1020 {
        mmio_write32(GICC_BASE + 0x10, iar); // unknown interrupt: just acknowledge it
    }
    // intid 1023 = spurious interrupt: nothing to do
}

// --- طبقة تحميل الملفات التنفيذية ELF ومساحة المستخدم ---
struct ElfProcess {
    pid: usize,
    name: String,
    entry_point: usize,
    memory_size: usize,
    privilege_level: &'static str,
}

static mut USER_PROCESSES: Option<Vec<ElfProcess>> = None;

fn init_elf_loader() {
    unsafe {
        let mut procs = Vec::new();
        procs.push(ElfProcess { pid: 201, name: "net_daemon.elf".to_string(), entry_point: 0x4008_0000, memory_size: 4096, privilege_level: "NOT RUNNING (placeholder)" });
        procs.push(ElfProcess { pid: 202, name: "gui_compositor.elf".to_string(), entry_point: 0x4009_0000, memory_size: 8192, privilege_level: "NOT RUNNING (placeholder)" });
        USER_PROCESSES = Some(procs);
    }
    log_audit("ELF_Loader", "USER_SPACE_INITIALIZED");
}

fn spawn_elf_process(name: &str, entry: usize) -> Result<usize, &'static str> {
    unsafe {
        if let Some(ref mut procs) = USER_PROCESSES {
            let new_pid = 200 + procs.len() + 1;
            procs.push(ElfProcess { pid: new_pid, name: name.to_string(), entry_point: entry, memory_size: 4096, privilege_level: "NOT RUNNING (placeholder)" });
            log_audit("ELF_Spawn", "SUCCESS");
            return Ok(new_pid);
        }
    }
    Err("Failed to spawn ELF process.")
}

fn get_user_processes() -> Vec<(usize, String, usize, usize, &'static str)> {
    let mut list = Vec::new();
    unsafe {
        if let Some(ref procs) = USER_PROCESSES {
            for p in procs {
                list.push((p.pid, p.name.clone(), p.entry_point, p.memory_size, p.privilege_level));
            }
        }
    }
    list
}

// --- نظام إدارة الذاكرة الافتراضية والصفحات المتقدم (MMU) ---
struct VirtualMemoryContext {
    process_id: usize,
    page_table_base: usize,
    isolated: bool,
}

static mut MMU_TABLES: Option<Vec<VirtualMemoryContext>> = None;

fn init_mmu_isolation() {
    unsafe {
        let mut contexts = Vec::new();
        contexts.push(VirtualMemoryContext { process_id: 101, page_table_base: 0x4000_1000, isolated: true });
        contexts.push(VirtualMemoryContext { process_id: 102, page_table_base: 0x4000_2000, isolated: true });
        MMU_TABLES = Some(contexts);
    }
}

fn check_memory_permission(pid: usize, target_addr: usize) -> bool {
    unsafe {
        if let Some(ref contexts) = MMU_TABLES {
            for ctx in contexts {
                if ctx.process_id == pid && ctx.isolated {
                    if target_addr >= 0x4010_0000 && target_addr < 0x4030_0000 { return true; }
                }
            }
        }
    }
    false
}

// --- محرك الواجهات الرسومية (Quantum Framebuffer GUI Manager) ---
struct FramebufferGUI {
    width: usize,
    height: usize,
    bpp: usize,
    active_windows: usize,
    base_address: usize,
}

static mut GUI_ENGINE: Option<FramebufferGUI> = None;

fn init_gui_engine() {
    unsafe {
        GUI_ENGINE = Some(FramebufferGUI { width: 0, height: 0, bpp: 0, active_windows: 0, base_address: 0x4000_0000 });
    }
}

fn get_gui_status() -> (usize, usize, usize, usize, usize) {
    unsafe {
        if let Some(ref gui) = GUI_ENGINE { (gui.width, gui.height, gui.bpp, gui.active_windows, gui.base_address) } else { (0, 0, 0, 0, 0) }
    }
}

// --- قائمة مهام تجريبية (PLACEHOLDER: لا توجد جدولة حقيقية بعد) ---
struct TaskControlBlock {
    id: usize,
    name: String,
    state: String,
    ticks_remaining: usize,
}

static mut TASK_SCHEDULER: Option<Vec<TaskControlBlock>> = None;
static mut CURRENT_TASK_INDEX: usize = 0;

fn init_scheduler() {
    unsafe {
        let mut tasks = Vec::new();
        tasks.push(TaskControlBlock { id: 1, name: "task_a (main)".to_string(), state: "RUNNING".to_string(), ticks_remaining: 10 });
        tasks.push(TaskControlBlock { id: 2, name: "task_b".to_string(), state: "READY".to_string(), ticks_remaining: 5 });
        tasks.push(TaskControlBlock { id: 3, name: "task_c".to_string(), state: "READY".to_string(), ticks_remaining: 8 });
        TASK_SCHEDULER = Some(tasks);
        CURRENT_TASK_INDEX = 0;
    }
}

fn yield_next_task() -> String {
    unsafe {
        if let Some(ref mut tasks) = TASK_SCHEDULER {
            tasks[CURRENT_TASK_INDEX].state = "READY".to_string();
            CURRENT_TASK_INDEX = (CURRENT_TASK_INDEX + 1) % tasks.len();
            tasks[CURRENT_TASK_INDEX].state = "RUNNING".to_string();
            return tasks[CURRENT_TASK_INDEX].name.clone();
        }
    }
    "Idle".to_string()
}

// --- مكدس الشبكات والتخزين ---
struct NetworkInterface {
    ip_address: String,
    status: String,
    tx_packets: usize,
    rx_packets: usize,
}

static mut NET_INTERFACE: Option<NetworkInterface> = None;

fn init_network() {
    unsafe {
        NET_INTERFACE = Some(NetworkInterface { ip_address: "none (no network driver)".to_string(), status: "Not implemented".to_string(), tx_packets: 0, rx_packets: 0 });
    }
}

fn get_network_info() -> (String, String, usize, usize) {
    unsafe {
        if let Some(ref net) = NET_INTERFACE { (net.ip_address.clone(), net.status.clone(), net.tx_packets, net.rx_packets) } else { ("Uninitialized".to_string(), "Down".to_string(), 0, 0) }
    }
}

struct PersistentStorage {
    disk_name: String,
    size_mb: usize,
    mounted: bool,
}

static mut STORAGE_DEVICE: Option<PersistentStorage> = None;

fn init_storage() {
    unsafe {
        STORAGE_DEVICE = Some(PersistentStorage { disk_name: "none (no storage driver)".to_string(), size_mb: 0, mounted: false });
    }
}

// --- بوابة نداءات النظام ---
fn execute_syscall(call_id: usize, arg: usize) -> isize {
    log_audit("Syscall_Invoke", "PROCESSING");
    match call_id {
        1 => get_uptime_seconds() as isize,
        2 => ALLOCATOR.used_bytes() as isize,
        3 => if arg == 76 { 1 } else { 0 },
        4 => 9999,
        5 => if check_memory_permission(101, arg) { 1 } else { 0 },
        6 => unsafe { CURRENT_TASK_INDEX as isize },
        7 => unsafe { USER_PROCESSES.as_ref().map_or(0, |p| p.len()) as isize },
        8 => unsafe { HARDWARE_SVC_CALLS_COUNT as isize },
        _ => -1,
    }
}

// --- محرك الأجهزة ---
struct DeviceDriver {
    name: &'static str,
    status: &'static str,
    address: usize,
}

static mut DRIVERS: Option<Vec<DeviceDriver>> = None;

fn init_drivers() {
    unsafe {
        let mut d_list = Vec::new();
        d_list.push(DeviceDriver { name: "PL011-UART", status: "Working", address: 0x0900_0000 });
        d_list.push(DeviceDriver { name: "Storage", status: "Not implemented", address: 0x0a00_0000 });
        d_list.push(DeviceDriver { name: "Placeholder subsystem", status: "Not implemented", address: 0x4000_0000 });
        d_list.push(DeviceDriver { name: "Network", status: "Not implemented", address: 0x0a00_1000 });
        d_list.push(DeviceDriver { name: "Shield", status: "Not implemented", address: 0x4008_0000 });
        DRIVERS = Some(d_list);
    }
}

fn get_drivers() -> Vec<(String, String, usize)> {
    let mut list = Vec::new();
    unsafe {
        if let Some(ref drivers) = DRIVERS {
            for d in drivers { list.push((d.name.to_string(), d.status.to_string(), d.address)); }
        }
    }
    list
}

// --- نظام التدقيق الأمني (Audit Logger) ---
struct AuditLogEntry {
    id: usize,
    action: String,
    result: String,
}

static mut AUDIT_LOGS: Option<Vec<AuditLogEntry>> = None;
static mut AUDIT_COUNTER: usize = 0;

fn init_audit() {
    unsafe {
        let mut logs = Vec::new();
        logs.push(AuditLogEntry { id: 1, action: "Kernel Initialization".to_string(), result: "INFO".to_string() });
        logs.push(AuditLogEntry { id: 2, action: "Placeholder subsystems registered".to_string(), result: "INFO".to_string() });
        AUDIT_LOGS = Some(logs);
        AUDIT_COUNTER = 2;
    }
}

fn log_audit(action: &str, result: &str) {
    unsafe {
        if let Some(ref mut logs) = AUDIT_LOGS {
            AUDIT_COUNTER += 1;
            logs.push(AuditLogEntry { id: AUDIT_COUNTER, action: action.to_string(), result: result.to_string() });
        }
    }
}

fn get_audit_logs() -> Vec<(usize, String, String)> {
    let mut list = Vec::new();
    unsafe {
        if let Some(ref logs) = AUDIT_LOGS {
            for l in logs { list.push((l.id, l.action.clone(), l.result.clone())); }
        }
    }
    list
}

// --- IPC Messaging ---
struct IpcMessage {
    sender: String,
    receiver: String,
    payload: String,
}

static mut IPC_MAILBOX: Option<Vec<IpcMessage>> = None;

fn init_ipc() {
    unsafe {
        let mut messages = Vec::new();
        messages.push(IpcMessage { sender: "task_a".to_string(), receiver: "task_b".to_string(), payload: "placeholder message".to_string() });
        IPC_MAILBOX = Some(messages);
    }
}

fn get_ipc_messages() -> Vec<(String, String, String)> {
    let mut list = Vec::new();
    unsafe {
        if let Some(ref mailbox) = IPC_MAILBOX {
            for m in mailbox { list.push((m.sender.clone(), m.receiver.clone(), m.payload.clone())); }
        }
    }
    list
}

// --- Quantum Pearl UI Theme ---
static mut CURRENT_THEME: &str = "Quantum Pearl (Default)";

fn set_system_theme(theme: &'static str) {
    unsafe { CURRENT_THEME = theme; }
    log_audit("Theme_Change", "SUCCESS");
}

fn get_system_theme() -> &'static str {
    unsafe { CURRENT_THEME }
}

fn get_uptime_seconds() -> u64 {
    let freq: u64;
    let count: u64;
    unsafe {
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq);
        core::arch::asm!("mrs {}, cntpct_el0", out(reg) count);
    }
    if freq == 0 { 0 } else { count / freq }
}

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};

struct SimpleAllocator {
    arena: AtomicUsize,
    end: AtomicUsize,
}

impl SimpleAllocator {
    fn used_bytes(&self) -> usize { self.arena.load(Ordering::Relaxed) - 0x4010_0000 }
    fn total_bytes(&self) -> usize { 0x4030_0000 - 0x4010_0000 }
}

unsafe impl GlobalAlloc for SimpleAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let align = layout.align();
        let current = self.arena.load(Ordering::Relaxed);
        let alloc_start = (current + align - 1) & !(align - 1);
        let alloc_end = alloc_start + size;
        if alloc_end <= self.end.load(Ordering::Relaxed) {
            self.arena.store(alloc_end, Ordering::Relaxed);
            alloc_start as *mut u8
        } else {
            core::ptr::null_mut()
        }
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static ALLOCATOR: SimpleAllocator = SimpleAllocator {
    arena: AtomicUsize::new(0x4010_0000),
    end: AtomicUsize::new(0x4030_0000),
};

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    print_str("\n[MMU] Enabling MMU (identity map)...\n");
    enable_mmu();
    print_str("[MMU] Enabled, still running.\n");
    print_mmu_status();
    init_audit();
    init_ipc();
    init_drivers();
    init_network();
    init_storage();
    init_mmu_isolation();
    init_gui_engine();
    init_scheduler();
    init_elf_loader();
    init_neural_coprocessor();
    init_quantum_shield();
    init_interstellar_net();
    init_neural_compositor();
    init_self_patch_engine();
    init_quantum_crypto();
    init_dimensional_memory();
    init_neural_intent();

    print_str("[IRQ] Setting up GICv2 and the generic timer (100 Hz)...\n");
    if init_timer_irq() {
        print_str("[IRQ] Timer interrupts enabled.\n");
    } else {
        print_str("[IRQ] Timer interrupts NOT enabled.\n");
    }
    print_str("\n--- AetherOS 76 Kernel Initialized (educational prototype) ---\n");
    print_str("Real: boot, UART shell, full-context exceptions, SVC, MMU, EL0 programs, timer interrupts, preemptive scheduling demo, bump heap. Everything marked [PLACEHOLDER] is display-only. Type 'help'.\n> ");

    let mut buffer = String::new();

    loop {
        if let Some(c) = read_char() {
            if c == b'\r' || c == b'\n' {
                print_str("\n");
                
                if buffer == "help" {
                    print_str("AetherOS 76 Commands:\n");
                    print_str(" - help: Show this menu\n");
                    print_str(" - ping: Test response\n");
                    print_str(" - mmu: Show MMU state (real registers)\n");
                    print_str(" - ticks: Show the real timer interrupt count (100 Hz)\n");
                    print_str(" - schedtest: Run two EL0 programs (A and B) switched by the timer for 3 s\n");
                    print_str(" - sleep N: Wait N seconds (max 30) driven by timer interrupts\n");
                    print_str(" - runuser hello: Run a real program in EL0 (prints, asks uptime, exits)\n");
                    print_str(" - runuser badmem: EL0 program reads kernel memory; expect it to be killed\n");
                    print_str(" - runuser badptr: EL0 program passes a kernel pointer to a syscall; expect rejection\n");
                    print_str(" - mmutest: Read unmapped memory; expect a data abort, then halt\n");
                    print_str(" - dimmem / portal: [PLACEHOLDER] display-only values\n");
                    print_str(" - intent / neuralio: [PLACEHOLDER] display-only values\n");
                    print_str(" - mutate / selfpatch: [PLACEHOLDER] increments a demo counter only\n");
                    print_str(" - crypto / entangled: [PLACEHOLDER] no real cryptography\n");
                    print_str(" - compositor / neuralui: [PLACEHOLDER] display-only values\n");
                    print_str(" - interstellar / netmesh: [PLACEHOLDER] no network stack\n");
                    print_str(" - shield: [PLACEHOLDER] no security mechanism\n");
                    print_str(" - scanshield: [PLACEHOLDER] no real scan, increments a demo counter\n");
                    print_str(" - ai / neural: [PLACEHOLDER] no AI model\n");
                    print_str(" - predict [number]: [PLACEHOLDER] computes (x*7+42)%100\n");
                    print_str(" - svc: Show real SVC trap count (decoded from ESR_EL1)\n");
                    print_str(" - triggersvc: Execute svc #0 from EL1 and trap it (real)\n");
                    print_str(" - apps / el0: [PLACEHOLDER] static list, no EL0 program runs\n");
                    print_str(" - gui: [PLACEHOLDER] no framebuffer driver\n");
                    print_str(" - sched: [PLACEHOLDER] static task list, no real scheduling\n");
                    print_str(" - yield: [PLACEHOLDER] moves a label, no real context switch\n");
                    print_str(" - netstatus: [PLACEHOLDER] no network driver\n");
                    print_str(" - storage: [PLACEHOLDER] no storage driver\n");
                    print_str(" - sysinfo: Show system info (uptime is real)\n");
                    print_str(" - audit: Show in-memory event log\n");
                    print_str(" - theme pearl / obsidian / matrix: stores a name only (no visual effect)\n");
                    print_str(" - clear: Clear screen\n");
                } else if buffer == "runuser hello" {
                    run_builtin_user(0);
                } else if buffer == "runuser badmem" {
                    run_builtin_user(1);
                } else if buffer == "runuser badptr" {
                    run_builtin_user(2);
                } else if buffer == "schedtest" {
                    run_scheduler_demo();
                } else if buffer == "ticks" {
                    print_str("=== Timer interrupts (real) ===\n");
                    let t_msg = format!(" - Timer frequency (CNTFRQ_EL0): {} Hz\n - Interrupt rate: 100 Hz (every 10 ms)\n - Interrupts counted by the IRQ handler: {}\n - Uptime from the hardware counter: {} s\n", timer_frequency(), timer_ticks(), get_uptime_seconds());
                    print_str(&t_msg);
                } else if buffer.starts_with("sleep ") {
                    if !irq_ready() {
                        print_str("Timer interrupts are not enabled.\n");
                    } else {
                        let mut secs = buffer[6..].parse::<u64>().unwrap_or(1);
                        if secs > 30 { secs = 30; }
                        let start = timer_ticks();
                        let target = start + secs * 100;
                        while timer_ticks() < target {
                            unsafe { core::arch::asm!("wfi"); }
                        }
                        let s_msg = format!("[SLEEP] woke up after {} timer interrupts (requested {} s)\n", timer_ticks() - start, secs);
                        print_str(&s_msg);
                    }
                } else if buffer == "mmu" {
                    print_mmu_status();
                } else if buffer == "mmutest" {
                    print_str("[MMU TEST] Reading unmapped address 0x80000000. Expect a data abort, then halt.\n");
                    let v = unsafe { core::ptr::read_volatile(0x8000_0000 as *const u64) };
                    print_str("[MMU TEST] FAILED: the read succeeded, value = ");
                    print_hex(v);
                    print_str("\n");
                } else if buffer == "ping" {
                    print_str("pong!\n");
                } else if buffer == "dimmem" || buffer == "portal" {
                    print_str("=== [PLACEHOLDER] Dimensional Memory (display-only) ===\n");
                    let (layer, portals, sandboxes, entropy) = shift_dimensional_memory();
                    let d_msg = format!(" - Sub-Space Layer: {}\n - Active Dimensional Portals: {}\n - Shadow Sandboxes: {}\n - Dimensional Entropy: {}\n", layer, portals, sandboxes, entropy);
                    print_str(&d_msg);
                } else if buffer == "intent" || buffer == "neuralio" {
                    print_str("=== [PLACEHOLDER] Neural Intent (display-only) ===\n");
                    let (status, rate, thought, nodes) = get_neural_intent_status();
                    let i_msg = format!(" - State: {}\n - Value: {}%\n - Text: {}\n - Value: {}\n", status, rate, thought, nodes);
                    print_str(&i_msg);
                } else if buffer == "mutate" || buffer == "selfpatch" {
                    print_str("=== [PLACEHOLDER] Self-Patching Engine (demo counter only) ===\n");
                    let (name, patches, stab, status) = trigger_kernel_mutation();
                    let m_msg = format!(" - Name: {}\n - Demo counter: {}\n - Stability: {}\n - Status: {}\n", name, patches, stab, status);
                    print_str(&m_msg);
                } else if buffer == "crypto" || buffer == "entangled" {
                    print_str("=== [PLACEHOLDER] Cryptography (NO real encryption) ===\n");
                    let (proto, hash_key, entropy, tunnels) = get_quantum_crypto_status();
                    let c_msg = format!(" - Protocol: {}\n - Fake constant: {}\n - Value: {}\n - Value: {}\n", proto, hash_key, entropy, tunnels);
                    print_str(&c_msg);
                } else if buffer == "compositor" || buffer == "neuralui" {
                    print_str("=== [PLACEHOLDER] Compositor (display-only) ===\n");
                    let (name, hz, wins, mode) = get_neural_compositor_status();
                    let comp_msg = format!(" - Name: {}\n - Value: {} Hz\n - Value: {}\n - Mode: {}\n", name, hz, wins, mode);
                    print_str(&comp_msg);
                } else if buffer == "interstellar" || buffer == "netmesh" {
                    print_str("=== [PLACEHOLDER] Network (no network stack) ===\n");
                    let (chan, latency, nodes, bw) = get_interstellar_status();
                    let net_msg = format!(" - Name: {}\n - Value: {} ns\n - Value: {}\n - Value: {}\n", chan, latency, nodes, bw);
                    print_str(&net_msg);
                } else if buffer == "shield" {
                    print_str("=== [PLACEHOLDER] Shield (no security mechanism) ===\n");
                    let (name, threat, attacks, sync) = trigger_shield_scan();
                    let s_msg = format!(" - Name: {}\n - Status: {}\n - Demo counter: {}\n - Flag: {}\n", name, threat, attacks, sync);
                    print_str(&s_msg);
                } else if buffer == "scanshield" {
                    print_str("[PLACEHOLDER] No real scan is performed. Demo counter incremented.\n");
                    let (_, threat, attacks, _) = trigger_shield_scan();
                    let scan_msg = format!("[PLACEHOLDER] Status: {} | Demo counter: {}\n", threat, attacks);
                    print_str(&scan_msg);
                } else if buffer == "ai" || buffer == "neural" {
                    print_str("=== [PLACEHOLDER] No AI model (display-only) ===\n");
                    let (model, acc, inf_count, shield) = get_neural_status();
                    let ai_msg = format!(" - Name: {}\n - Value: {}%\n - Demo counter: {}\n - Text: {}\n", model, acc, inf_count, shield);
                    print_str(&ai_msg);
                } else if buffer.starts_with("predict ") {
                    let val_str = &buffer[8..];
                    let mut input_val = 42;
                    if let Ok(num) = val_str.parse::<usize>() {
                        input_val = num;
                    }
                    let prediction = run_neural_inference(input_val);
                    let p_msg = format!("[PLACEHOLDER] Formula (x*7+42)%100: input {} -> {}\n", input_val, prediction);
                    print_str(&p_msg);
                } else if buffer == "svc" {
                    print_str("=== Hardware SVC & ESR_EL1 Trap Monitor ===\n");
                    unsafe {
                        let svc_count = HARDWARE_SVC_CALLS_COUNT;
                        let svc_msg = format!(" - Total Successfully Trapped SVCs: {}\n - ESR_EL1 decoding: EC 0x15 (SVC) is recognised\n - Note: all SVCs so far come from EL1; no EL0 program runs yet\n", svc_count);
                        print_str(&svc_msg);
                    }
                } else if buffer == "triggersvc" {
                    simulate_user_space_svc_trigger();
                    print_str("[Kernel]: svc #0 executed from EL1 and handled by the exception vector (real trap, not from EL0). Check 'svc'.\n");
                } else if buffer == "apps" || buffer == "el0" {
                    print_str("=== [PLACEHOLDER] Static process list (no EL0 program runs) ===\n");
                    for (pid, name, entry, size, priv_lvl) in get_user_processes() {
                        let p_msg = format!(" [PID: {}] Name: {} | Entry: {:#x} | Size: {} bytes | Level: {}\n", pid, name, entry, size, priv_lvl);
                        print_str(&p_msg);
                    }
                } else if buffer == "gui" {
                    print_str("=== [PLACEHOLDER] GUI (no framebuffer driver) ===\n");
                    let (w, h, bpp, wins, addr) = get_gui_status();
                    let g_msg = format!(" - Resolution: {}x{} @ {}bpp | Windows: {} | Base: {:#x}\n", w, h, bpp, wins, addr);
                    print_str(&g_msg);
                } else if buffer == "sched" {
                    print_str("=== [PLACEHOLDER] Task list (no real scheduling) ===\n");
                    unsafe {
                        if let Some(ref tasks) = TASK_SCHEDULER {
                            for (idx, t) in tasks.iter().enumerate() {
                                let marker = if idx == CURRENT_TASK_INDEX { "--> [ACTIVE]" } else { "    [WAITING]" };
                                let t_msg = format!(" {} Task ID: {} | Name: {} | State: {}\n", marker, t.id, t.name, t.state);
                                print_str(&t_msg);
                            }
                        }
                    }
                } else if buffer == "yield" {
                    let next_task = yield_next_task();
                    let y_msg = format!("[Scheduler]: [PLACEHOLDER] Label moved to: {} (no real context switch)\n", next_task);
                    print_str(&y_msg);
                } else if buffer == "netstatus" {
                    print_str("=== [PLACEHOLDER] Network (no network driver) ===\n");
                    let (ip, status, tx, rx) = get_network_info();
                    let n_msg = format!(" - IP: {} | Status: {} | TX: {} | RX: {}\n", ip, status, tx, rx);
                    print_str(&n_msg);
                } else if buffer == "storage" {
                    print_str("=== [PLACEHOLDER] Storage (no storage driver) ===\n");
                    unsafe {
                        if let Some(ref store) = STORAGE_DEVICE {
                            let s_msg = format!(" - Device: {} | Capacity: {} MB | Status: Not implemented\n", store.disk_name, store.size_mb);
                            print_str(&s_msg);
                        }
                    }
                } else if buffer == "sysinfo" {
                    print_str("=== AetherOS 76 System Info ===\n");
                    print_str(" - Architecture: aarch64 (Cortex-A57 Virt)\n");
                    print_str(" - Real: UART shell, exception vectors (full context save), SVC, MMU, EL0 user programs, bump allocator, timer uptime\n");
                    let uptime = get_uptime_seconds();
                    let uptime_msg = format!(" - Uptime: {} seconds\n", uptime);
                    print_str(&uptime_msg);
                    print_str(" - Status: Educational prototype. Other subsystems are placeholders.\n");
                } else if buffer == "audit" {
                    print_str("=== In-memory event log ===\n");
                    for (id, action, result) in get_audit_logs() {
                        let audit_msg = format!(" [Audit #{}] Action: {} -> Status: {}\n", id, action, result);
                        print_str(&audit_msg);
                    }
                } else if buffer == "theme pearl" {
                    set_system_theme("Quantum Pearl (Luminous White & Silver)");
                    print_str("[Theme]: Stored pearl (no visual effect yet).\n");
                } else if buffer == "theme obsidian" {
                    set_system_theme("Obsidian Secure (Deep Dark & Emerald)");
                    print_str("[Theme]: Stored obsidian (no visual effect yet).\n");
                } else if buffer == "theme matrix" {
                    set_system_theme("Matrix Neon (Cyber Green & Black)");
                    print_str("[Theme]: Stored matrix (no visual effect yet).\n");
                } else if buffer == "clear" {
                    print_str("\x1b[H\x1b[2J");
                } else if !buffer.is_empty() {
                    print_str("Unknown command: ");
                    print_str(&buffer);
                    print_str("\n");
                }
                
                buffer.clear();
                print_str("> ");
            } else if c == 8 || c == 127 {
                if !buffer.is_empty() {
                    buffer.pop();
                    print_str("\x08 \x08");
                }
            } else if c >= 32 && c < 127 {
                buffer.push(c as char);
                print_char(c);
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    print_str("\nKERNEL PANIC!\n");
    loop {}
}
