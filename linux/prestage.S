/* In front of OpenSBI fw_dynamic, at the reset PC: heliodor's
 * test/linux/fw/opensbi_prestage.S, without the RNMI part (RNMI_EN is 0 in
 * this SoC). Every hart jumps to OpenSBI with
 *   a0 = mhartid, a1 = DTB_ADDR, a2 = &fw_dynamic_info,
 * which names the kernel in S-mode as the next stage and hart 0 as the boot
 * hart. */
#ifndef DTB_ADDR
#error "define DTB_ADDR"
#endif
#define FW_ADDR     0x80100000
#define KERNEL_ADDR 0x80200000

    .section .text.start, "ax"
    .global _start
_start:
    csrw mie, zero
    li   t0, 1
    slli t0, t0, 42             /* mstatus.MDT */
    csrc mstatus, t0
    csrr a0, mhartid
    li   a1, DTB_ADDR
    la   a2, fw_info
    li   t0, FW_ADDR
    jr   t0
    .balign 8
fw_info:
    .dword 0x4942534f           /* magic "OSBI" */
    .dword 2                    /* version */
    .dword KERNEL_ADDR          /* next_addr */
    .dword 1                    /* next_mode: S */
    .dword 0                    /* options: keep the boot banner */
    .dword 0                    /* boot_hart */
