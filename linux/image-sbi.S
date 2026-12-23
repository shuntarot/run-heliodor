/* OpenSBI, the kernel and the device tree, as they are put in memory, and
 * the two things the host watches: tohost (the device tree's poweroff and
 * reboot syscon) and the RTT control block, which OpenSBI sets up. */
    .section .opensbi, "ax"
    .incbin OPENSBI_FILE
    .section .kernel, "a"
    .incbin KERNEL_FILE
    .section .dtb, "a"
    .incbin DTB_FILE

    .section .tohost, "aw"
    .balign 8
    .global tohost
tohost:   .dword 0
    .global fromhost
fromhost: .dword 0

    .section .console, "aw", @nobits
    .balign 8
    .global _SEGGER_RTT
    .type _SEGGER_RTT, @object
_SEGGER_RTT:
    .skip 176
    .size _SEGGER_RTT, 176
    .skip 0x4000 - 176
