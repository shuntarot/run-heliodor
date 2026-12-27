//! Why a vector memset is slow on this core, in core cycles (mcycle).
//!
//! glibc 2.43 picks a vector memset when the kernel reports V: one loop of
//! `vsetvli e8, m8` and `vse8.v`, with no scalar path for short lengths. Its
//! scalar memset stores bytes up to an 8-byte boundary, then 64 bytes a turn
//! with eight `sd`, then 8 bytes a turn, then the last bytes one at a time.
//! Both are written here in assembly in the same shape.
//!
//! 1. What one unit-stride vector store and load costs, at each element
//!    width (e8 to e64) and at LMUL 1 and 8, on 4 KB held in the L1
//!    D-cache; and `vmv.v.x`, which does not touch memory.
//! 2. Cycles for one memset call, scalar and vector, from 8 bytes to 4 KB,
//!    held in the L1 D-cache, from an 8-byte boundary and 3 bytes past one.
//!
//! The kernels are inline assembly, so the compiler needs no V target
//! feature.

#![no_std]
#![no_main]

use core::arch::{asm, global_asm};

use heliodor_bsp::{entry, exit, println, riscv};
use riscv::register::mcycle;

/// Cached DRAM past the program's 32 MB: nothing else uses it.
const BUF: usize = 0x8400_0000;

/// Bytes in the buffer of part 1: it fits in the L1 D-cache.
const SPAN: usize = 4096;
/// Passes over it in part 1, after one to warm up.
const PASSES: usize = 64;
/// Calls per size in part 2, after one to warm up.
const CALLS: usize = 64;

const SIZES: &[usize] = &[8, 16, 32, 64, 128, 256, 512, 1024, 4096];

/// Turns the vector unit on: mstatus.VS = Initial.
fn vector_on() {
    unsafe { asm!("csrs mstatus, {0}", in(reg) 1usize << 9) };
}

/// VLENB, bytes in one vector register.
fn vlenb() -> usize {
    let v: usize;
    unsafe {
        asm!(".option push", ".option arch, +v", "csrr {0}, vlenb", ".option pop",
             out(reg) v)
    };
    v
}

/// Runs `f` and returns the cycles it took.
fn timed(f: impl FnOnce()) -> u64 {
    let t0 = mcycle::read64();
    f();
    mcycle::read64() - t0
}

// --- Part 1: one vector instruction ------------------------------------------

/// Stores and loads over `bytes` from `p` at one element width and LMUL,
/// as many instructions as it takes; each returns how many it ran. `$sh` is
/// log2 of the bytes in an element.
macro_rules! vmem {
    ($store:ident, $load:ident, $sew:literal, $lmul:literal, $sh:literal) => {
        #[inline(never)]
        fn $store(p: *mut u8, bytes: usize) -> usize {
            let k: usize;
            unsafe {
                asm!(
                    ".option push",
                    ".option arch, +v",
                    concat!("vsetvli t0, zero, e", $sew, ", ", $lmul, ", ta, ma"),
                    "vmv.v.i v8, 0",
                    "li {k}, 0",
                    "2:",
                    concat!("vsetvli t0, {n}, e", $sew, ", ", $lmul, ", ta, ma"),
                    concat!("vse", $sew, ".v v8, ({p})"),
                    "sub {n}, {n}, t0",
                    concat!("slli t0, t0, ", $sh),
                    "add {p}, {p}, t0",
                    "addi {k}, {k}, 1",
                    "bnez {n}, 2b",
                    ".option pop",
                    p = inout(reg) p => _,
                    n = inout(reg) bytes >> $sh => _,
                    k = out(reg) k,
                    out("t0") _,
                    out("v8") _, out("v9") _, out("v10") _, out("v11") _,
                    out("v12") _, out("v13") _, out("v14") _, out("v15") _,
                    options(nostack),
                );
            }
            k
        }

        #[inline(never)]
        fn $load(p: *const u8, bytes: usize) -> usize {
            let k: usize;
            unsafe {
                asm!(
                    ".option push",
                    ".option arch, +v",
                    "li {k}, 0",
                    "2:",
                    concat!("vsetvli t0, {n}, e", $sew, ", ", $lmul, ", ta, ma"),
                    concat!("vle", $sew, ".v v16, ({p})"),
                    "sub {n}, {n}, t0",
                    concat!("slli t0, t0, ", $sh),
                    "add {p}, {p}, t0",
                    "addi {k}, {k}, 1",
                    "bnez {n}, 2b",
                    ".option pop",
                    p = inout(reg) p => _,
                    n = inout(reg) bytes >> $sh => _,
                    k = out(reg) k,
                    out("t0") _,
                    out("v16") _, out("v17") _, out("v18") _, out("v19") _,
                    out("v20") _, out("v21") _, out("v22") _, out("v23") _,
                    options(nostack),
                );
            }
            k
        }
    };
}

vmem!(vse8_m1, vle8_m1, "8", "m1", 0);
vmem!(vse8_m8, vle8_m8, "8", "m8", 0);
vmem!(vse16_m1, vle16_m1, "16", "m1", 1);
vmem!(vse16_m8, vle16_m8, "16", "m8", 1);
vmem!(vse32_m1, vle32_m1, "32", "m1", 2);
vmem!(vse32_m8, vle32_m8, "32", "m8", 2);
vmem!(vse64_m1, vle64_m1, "64", "m1", 3);
vmem!(vse64_m8, vle64_m8, "64", "m8", 3);

/// `vmv.v.x` at e8 over as many elements as `bytes`, the same loop without
/// memory; returns how many it ran.
macro_rules! vmv {
    ($name:ident, $lmul:literal) => {
        #[inline(never)]
        fn $name(_p: *mut u8, bytes: usize) -> usize {
            let k: usize;
            unsafe {
                asm!(
                    ".option push",
                    ".option arch, +v",
                    "li {k}, 0",
                    "2:",
                    concat!("vsetvli t0, {n}, e8, ", $lmul, ", ta, ma"),
                    "vmv.v.x v8, {n}",
                    "sub {n}, {n}, t0",
                    "addi {k}, {k}, 1",
                    "bnez {n}, 2b",
                    ".option pop",
                    n = inout(reg) bytes => _,
                    k = out(reg) k,
                    out("t0") _,
                    out("v8") _, out("v9") _, out("v10") _, out("v11") _,
                    out("v12") _, out("v13") _, out("v14") _, out("v15") _,
                    options(nostack),
                );
            }
            k
        }
    };
}

vmv!(vmv_m1, "m1");
vmv!(vmv_m8, "m8");

struct Kernel {
    label: &'static str,
    run: fn(*mut u8, usize) -> usize,
    /// Bytes in an element.
    elem: usize,
}

fn as_load(f: fn(*const u8, usize) -> usize) -> fn(*mut u8, usize) -> usize {
    // A load kernel only reads through the pointer.
    unsafe { core::mem::transmute(f) }
}

/// One row of part 1: cycles per instruction and per element, and bytes per
/// cycle, in hundredths.
fn part1_row(k: &Kernel) {
    let p = BUF as *mut u8;
    let n = (k.run)(p, SPAN);
    let c = timed(|| {
        for _ in 0..PASSES {
            (k.run)(p, SPAN);
        }
    });
    let insns = (n * PASSES) as u64;
    let elems = (SPAN / k.elem * PASSES) as u64;
    let per_insn = c * 100 / insns;
    let per_elem = c * 100 / elems;
    let bpc = (SPAN * PASSES) as u64 * 100 / c;
    println!(
        "{:>12} {:>6} {:>6}.{:02} {:>6}.{:02} {:>4}.{:02}",
        k.label,
        SPAN / k.elem / n,
        per_insn / 100,
        per_insn % 100,
        per_elem / 100,
        per_elem % 100,
        bpc / 100,
        bpc % 100
    );
}

// --- Part 2: memset -----------------------------------------------------------

extern "C" {
    fn memset_vector(p: *mut u8, c: i32, n: usize) -> *mut u8;
    fn memset_scalar(p: *mut u8, c: i32, n: usize) -> *mut u8;
}

global_asm!(
    ".option push",
    ".option arch, +v",
    // The vector memset: the whole length in e8 at LMUL 8.
    ".globl memset_vector",
    "memset_vector:",
    "    mv a5, a0",
    "    vsetvli a3, a2, e8, m8, ta, ma",
    "    vmv.v.x v0, a1",
    "1:  vse8.v v0, (a5)",
    "    sub a2, a2, a3",
    "    add a5, a5, a3",
    "    vsetvli a3, a2, e8, m8, ta, ma",
    "    bnez a2, 1b",
    "    ret",
    ".option pop",
    // The scalar memset: bytes up to an 8-byte boundary, 64 bytes a turn,
    // 8 bytes a turn, then the last bytes.
    ".globl memset_scalar",
    "memset_scalar:",
    "    mv a5, a0",
    "    li a4, 7",
    "    bgeu a4, a2, 5f",
    // a4: the byte in all eight bytes.
    "    andi a4, a1, 0xff",
    "    li a6, 0x0101010101010101",
    "    mul a4, a4, a6",
    "1:  andi a3, a5, 7",
    "    beqz a3, 2f",
    "    sb a1, 0(a5)",
    "    addi a5, a5, 1",
    "    addi a2, a2, -1",
    "    j 1b",
    "2:  srli a6, a2, 6",
    "    beqz a6, 4f",
    "3:  sd a4, 0(a5)",
    "    sd a4, 8(a5)",
    "    sd a4, 16(a5)",
    "    sd a4, 24(a5)",
    "    sd a4, 32(a5)",
    "    sd a4, 40(a5)",
    "    sd a4, 48(a5)",
    "    sd a4, 56(a5)",
    "    addi a5, a5, 64",
    "    addi a6, a6, -1",
    "    bnez a6, 3b",
    "4:  srli a6, a2, 3",
    "    andi a6, a6, 7",
    "    beqz a6, 6f",
    "7:  sd a4, 0(a5)",
    "    addi a5, a5, 8",
    "    addi a6, a6, -1",
    "    bnez a6, 7b",
    "6:  andi a2, a2, 7",
    "5:  add a4, a5, a2",
    "    beqz a2, 9f",
    "8:  sb a1, 0(a5)",
    "    addi a5, a5, 1",
    "    bne a5, a4, 8b",
    "9:  ret",
);

type Memset = unsafe extern "C" fn(*mut u8, i32, usize) -> *mut u8;

/// Sets `n` bytes at `p` with `f`, checks them and the bytes on each side,
/// then returns the cycles of one call, from `CALLS` calls.
fn memset_cycles(f: Memset, p: *mut u8, n: usize, name: &str) -> u64 {
    unsafe {
        // Guard bytes on each side, then the call to check and warm up.
        core::ptr::write_bytes(p.sub(8), 0x55, n + 16);
        f(p, 0xa7, n);
        for i in 0..n {
            if p.add(i).read_volatile() != 0xa7 {
                println!("{name}: wrong byte {i} of {n}");
                exit(1);
            }
        }
        if p.sub(1).read_volatile() != 0x55 || p.add(n).read_volatile() != 0x55 {
            println!("{name}: wrote outside {n} bytes");
            exit(1);
        }
    }
    let c = timed(|| {
        for k in 0..CALLS {
            unsafe { f(p, k as i32, n) };
        }
    });
    c / CALLS as u64
}

#[entry]
fn main() -> ! {
    vector_on();
    println!("memsetv: vector stores and memset, core cycles");
    println!("VLENB {} (VLEN {} bits)", vlenb(), vlenb() * 8);

    println!();
    println!("1. one instruction, over {SPAN} bytes in the L1 D-cache");
    println!(
        "{:>12} {:>6} {:>9} {:>9} {:>7}",
        "instruction", "elems", "cyc/insn", "cyc/elem", "B/cyc"
    );
    let kernels = [
        Kernel { label: "vse8 m1", run: vse8_m1, elem: 1 },
        Kernel { label: "vse8 m8", run: vse8_m8, elem: 1 },
        Kernel { label: "vse16 m1", run: vse16_m1, elem: 2 },
        Kernel { label: "vse16 m8", run: vse16_m8, elem: 2 },
        Kernel { label: "vse32 m1", run: vse32_m1, elem: 4 },
        Kernel { label: "vse32 m8", run: vse32_m8, elem: 4 },
        Kernel { label: "vse64 m1", run: vse64_m1, elem: 8 },
        Kernel { label: "vse64 m8", run: vse64_m8, elem: 8 },
        Kernel { label: "vle8 m1", run: as_load(vle8_m1), elem: 1 },
        Kernel { label: "vle8 m8", run: as_load(vle8_m8), elem: 1 },
        Kernel { label: "vle16 m1", run: as_load(vle16_m1), elem: 2 },
        Kernel { label: "vle16 m8", run: as_load(vle16_m8), elem: 2 },
        Kernel { label: "vle32 m1", run: as_load(vle32_m1), elem: 4 },
        Kernel { label: "vle32 m8", run: as_load(vle32_m8), elem: 4 },
        Kernel { label: "vle64 m1", run: as_load(vle64_m1), elem: 8 },
        Kernel { label: "vle64 m8", run: as_load(vle64_m8), elem: 8 },
        Kernel { label: "vmv.v.x m1", run: vmv_m1, elem: 1 },
        Kernel { label: "vmv.v.x m8", run: vmv_m8, elem: 1 },
    ];
    for k in &kernels {
        part1_row(k);
    }

    println!();
    println!("2. cycles per memset call, in the L1 D-cache, mean of {CALLS}");
    println!(
        "{:>6} {:>8} {:>8} {:>7} {:>8} {:>8} {:>7}",
        "bytes", "scalar", "vector", "ratio", "scalar+3", "vector+3", "ratio"
    );
    let base = (BUF + 64 * 1024) as *mut u8;
    for &n in SIZES {
        let s0 = memset_cycles(memset_scalar, base, n, "scalar");
        let v0 = memset_cycles(memset_vector, base, n, "vector");
        let s3 = memset_cycles(memset_scalar, unsafe { base.add(3) }, n, "scalar+3");
        let v3 = memset_cycles(memset_vector, unsafe { base.add(3) }, n, "vector+3");
        let (r0, r3) = (v0 * 10 / s0.max(1), v3 * 10 / s3.max(1));
        println!(
            "{:>6} {:>8} {:>8} {:>5}.{} {:>8} {:>8} {:>5}.{}",
            n, s0, v0, r0 / 10, r0 % 10, s3, v3, r3 / 10, r3 % 10
        );
    }

    println!();
    println!("memsetv: done");
    exit(0)
}
