/* One ELF for `hio cpu boot`: the pre-stage at the reset PC, OpenSBI
 * fw_dynamic at its FW_TEXT_START, the kernel, the device tree, and tohost
 * and the RTT console where the device tree's syscon and rtt nodes say. */
OUTPUT_ARCH(riscv)

SECTIONS
{
  . = 0x80000000;
  .text : { *(.text.start) *(.text .text.*) }

  . = 0x80100000;
  .opensbi : { KEEP(*(.opensbi)) }

  . = 0x80200000;
  .kernel : { KEEP(*(.kernel)) }

  . = DTB_ADDR;
  .dtb : { KEEP(*(.dtb)) }

  /* Past the 32 MB the core caches. */
  . = 0x82000000;
  .tohost : { KEEP(*(.tohost)) }
  . = 0x82004000;
  .console (NOLOAD) : { KEEP(*(.console)) }
}
