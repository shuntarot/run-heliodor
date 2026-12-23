# Linux

`linux/` builds Linux 6.6 with a busybox shell, and boots it with its console
on RTT. It downloads the sources into `linux/build/` (checked by sha256).
`linux/fw.S` is a small SBI firmware: it puts the console on RTT, starts the
other harts, and ends `hio cpu boot` on a shutdown.

```bash
make -C linux
hio --regs hns/vcu118/regs.json cpu boot linux/linux.elf
make -C linux run-emu      # four harts on QEMU
```

The shell is on the console; `exit` powers off.

One kernel serves every build; the device tree says how many harts there
are and how much memory. `linux.elf` is for one hart, `linux-smp4.elf` for
four.

Built with `-DEMULATE_TIME`, the firmware serves a core with no `time` CSR,
such as Rocket: `rdtime` traps to M-mode, and the firmware answers with the
CLINT's mtime. Other illegal instructions go on to S-mode. The core must put
the instruction in mtval.

With `-DEMULATE_MISALIGNED`, it does the misaligned loads and stores the
core traps on, a byte at a time through the translation of the mode that
trapped. Linux 6.6 expects the firmware to (it checks their speed at boot),
and does not do them itself in S-mode. A fault on the way goes to S-mode as
that access's page fault; a misaligned atomic goes to S-mode as it is.

With `-DPMP`, it opens all memory to S-mode and U-mode through PMP entry 0,
for a core that has PMP (Rocket and heliodor do; `linux.elf` and
`linux-smp4.elf` are built with it).

## Linux 7.3.9 through OpenSBI, with AIA

`linux-sbi.elf` boots Linux the way heliodor's own `test/linux/` does: the
kernel release (7.3.9) and config (`kernel_base.config` and `kernel.frag`),
OpenSBI v1.9 with heliodor's patches, and a device tree from its
`linux_n1.dts`. The interrupts go through the AIA: the IMSIC gives the
IPIs, and the APLIC forwards in MSI mode. The kernel uses Sstc for its
timer, the SBI PMU for the counters, and V.

```bash
make -C linux linux-sbi.elf
hio --regs hns/vcu118/regs.json cpu boot linux/linux-sbi.elf
```

It needs heliodor's checkout for its `test/linux/` (`HELIODOR`, by default
next to this repository, as `Veryl.toml` expects).

What differs from heliodor's own boot, and why:

- **The console is RTT.** `opensbi-rtt.patch` adds an OpenSBI console
  driver (`segger,rtt`) that sets up the RTT control block; Linux reaches it
  through the SBI debug console (`hvc0`). The block is in the memory the
  core does not cache, and OpenSBI gives M-mode a region for it (with
  Smepmp, M-mode reaches only the regions it is given).
- **The run ends through `tohost`.** OpenSBI's `syscon-poweroff` and
  `syscon-reboot` write 1 and 3 to `tohost`, which `hio cpu boot` watches,
  as in heliodor's tests. It too is in the memory the core does not cache.
- **A pre-stage at the reset PC.** The reset PC is the start of DRAM, not a
  ROM, so `prestage.S` sits there and OpenSBI `fw_dynamic` at
  0x8010_0000. Like heliodor's ROM pre-stage, it passes the device tree and
  `fw_dynamic_info`; it leaves out the RNMI part (`RNMI_EN` is 0 here).
- **`kernel-board.frag`** adds what busybox needs (`/proc`, `devtmpfs`,
  scripts, futexes and so on), and sets HZ to 100: the tick runs on
  wall-clock time, so at 20 MHz it costs 50 to 100 times what it does on a
  chip at 1 to 2 GHz.
- **The device tree** has 2 GB of memory and mtime at 2 MHz, and leaves out
  the power controller and its idle state (not in this SoC's address map),
  the RERI banks (`RERI_EN` is 0), the UART, and Zkr (no entropy source is
  connected).

With V in the device tree, glibc picks its vector string and memory
functions, and heliodor's vector loads and stores are slower than its
scalar ones (`membwv`). Programs built for rv64gc run slower for it.
