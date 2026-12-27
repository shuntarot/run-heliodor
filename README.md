# run-heliodor

Runs the [heliodor](https://github.com/dalance/heliodor) RISC-V core (RV64GC,
out of order) in the Veryl simulator or on a Xilinx VCU118, with
[veryl-harness](https://github.com/shuntarot/uharness). The core fetches,
loads and stores through one memory, which the host fills before the core
starts.

`rtl/heliodor_sys.veryl` is heliodor's SoC (`heliodor_soc_smp`): the 2-wide
core with its caches, the shared L2, CLINT, the AIA interrupt controllers
(an APLIC and an IMSIC per hart) and Debug Module. The SoC ends in one AXI4
master, which goes to the harness's `dram`, and the Debug Module's DMI goes
to the host, so `hio cpu` (`info`, `halt`, `regs`, `step`, `break`, ...)
works on the running core. The SoC's I/O slave port goes to the host too
(bundle `io`): its reads and writes of DRAM are coherent with the caches.

## Address map

| Address | Size | Region |
|---|---|---|
| `0x0000_4000` – `0x0000_5FFF` | 8 KB | Debug Module |
| `0x0200_0000` – `0x0200_FFFF` | 64 KB | CLINT |
| `0x0C00_0000` – `0x0C3F_FFFF` | 4 MB | APLIC, machine domain |
| `0x0D00_0000` – `0x0D00_3FFF` | 16 KB | APLIC, supervisor domain |
| `0x1000_0000` – `0x1000_0FFF` | 4 KB | UART (not connected; the console is RTT) |
| `0x2400_0000` – `0x240F_FFFF` | 1 MB | IMSIC, machine files |
| `0x2800_0000` – `0x280F_FFFF` | 1 MB | IMSIC, supervisor and guest files |
| `0x8000_0000` – `0x81FF_FFFF` | 32 MB | DRAM, cached: the reset PC, the program |
| `0x8200_0000` – `0x83FF_FFFF` | 32 MB | DRAM, not cached: the RTT console, `tohost` |
| `0x8400_0000` – `0xFFFF_FFFF` | 1984 MB | DRAM, cached |

Every other address is a hole. The caches write back and nothing writes them
back to DRAM, so what the host must see goes to the 32 MB that are not
cached. `hio cpu mem --sba` reads cached memory as the core sees it, and so
does the `io` bundle (`hio read io 0x80000000`), which takes the DUT's own
addresses.

## Requirements

- Veryl 0.23.0 or newer, with `veryl-harness` and `hio` from veryl-harness
- [heliodor](https://github.com/dalance/heliodor) at commit `ecafb2c3`,
  cloned beside this directory
  (`git clone https://github.com/dalance/heliodor ../heliodor`, then
  `git -C ../heliodor checkout ecafb2c3`). `veryl build` also tries to
  build heliodor's spike co-simulation component and reports an error when
  spike is missing; the design does not use it, and the build goes on
- Vivado and a VCU118, for the board
- Rust through rustup, for the firmware
- `riscv64-unknown-elf-gcc` for `asm/` and riscv-tests;
  `riscv64-unknown-linux-gnu-gcc`, `dtc` and `curl` for Linux

Put paths for your machine in `local.mk` (`CROSS`, `LINUX_CROSS`, `RISCV_TESTS`).

## Run

In the simulator:

```bash
veryl harness gen --target sim
veryl harness sim          # builds, then waits for hio; leave it running
hio run bringup.hio        # in another terminal
```

`bringup.hio` loads `asm/smoke.elf` (`make -C asm`), runs it, and reads back
what it wrote.

On the VCU118 (20 MHz; a build takes about 3 hours):

```bash
veryl harness gen --target xilinx/vcu118 --transport pcie -o hns/vcu118
make -C hns/vcu118/syn
hio --regs hns/vcu118/regs.json program
hio --regs hns/vcu118/regs.json run bringup.hio
```

The window is on JTAG and on PCIe. PCIe is faster: add `-p` and run `hio` as
root (`sudo "$(command -v hio)" -p ...`).

The memory port has the harness's latency model (`model = true` in
`Harness.toml` and `Harness.smp4.toml`), to run the core against a slower
memory, such as an ASIC's DRAM at its own clock. With nothing set it adds
one cycle; this holds every read and write for 160 cycles at the core's AXI
port:

```bash
hio --regs hns/vcu118/regs.json write mem_rd_latency 160
hio --regs hns/vcu118/regs.json write mem_wr_latency 160
```

Firmware runs with `cargo run -p <app>`, and Linux with
`hio cpu boot linux/linux.elf` (Linux 6.6 on a small firmware) or
`linux/linux-sbi.elf` (Linux 7.3.9 through OpenSBI and the AIA, as heliodor
boots it):

- [doc/apps.md](doc/apps.md): the firmware (`hello`, `console`, `memlat`, `membw`,
  `membwv`, `memsetv`, `issue`) and riscv-tests
- [doc/linux.md](doc/linux.md): Linux

## Size

LUT and FF counts, block RAM in 36 Kb blocks, after place and route. The
core is the DUT alone; the design adds the harness, with the memory latency
model (`model = true`), and the board's memory controller. On the VCU118 the
core also takes 33 UltraRAMs. The VU440 row is from an older heliodor; it
has not been built since.

| Board | Clock | Core LUT / FF / BRAM / DSP | Design LUT / FF / BRAM / DSP |
|---|---|---|---|
| VCU118, PCIe | 20 MHz | 375,995 / 141,970 / 63.5 / 124 | 415,161 / 183,313 / 111 / 127 |
| VU440, PCIe, four harts | 10 MHz | 1,282,907 / 396,105 / 150 / 1,396 | 1,331,077 / 433,286 / 184.5 / 1,399 |

## Files

| | |
|---|---|
| `rtl/` | the SoC (`heliodor_sys.veryl`) and its tops, with one hart and with four |
| `Harness.toml`, `Harness.smp4.toml` | where each port goes, for one hart and for four |
| `vivado.tcl` | synthesis directives |
| `asm/` | the bring-up program |
| `riscv-tests/` | riscv-tests' isa tests, linked for this board |
| `bsp/`, `apps/` | the firmware's startup and console, and the programs |
| `linux/` | Linux, busybox, the SBI firmware, and the OpenSBI boot |

## License

MIT (`LICENSE`).
