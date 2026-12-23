# make -C linux    builds linux.elf (one hart, the VCU118) and linux-smp4.elf
#                  (four harts, the fp1): Linux with busybox on heliodor,
#                  console on RTT
# make -C linux linux-sbi.elf    Linux 7.3.9 through OpenSBI, as heliodor's
#                  own test/linux/ builds it: one hart, the VCU118, AIA
# make -C linux run-emu    linux-smp4.elf's on QEMU, with four harts
#
# It downloads Linux and busybox into build/ (checked by sha256), builds
# both, and puts them in one ELF with the firmware and the device tree. Run
# it with `hio --regs hns/vcu118/regs.json cpu boot linux/linux.elf`.
#
# LINUX_CROSS is a riscv64 Linux toolchain (glibc), for busybox and the
# kernel; set it in local.mk.
-include ../local.mk
LINUX_CROSS ?= riscv64-unknown-linux-gnu-
JOBS  ?= $(shell nproc)

LINUX_VER   := 6.6.159
LINUX_SHA   := 7206727244da5d85f4a03758d29e1c0673f2f01877793f494c0f3638c46b8fa5
LINUX_URL   := https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-$(LINUX_VER).tar.xz
# What heliodor's test/linux/build.sh uses (KERNEL_TAG, OPENSBI_TAG).
LINUX7_VER  := 7.3.9
LINUX7_SHA  := 0b4e36affa68dcfe85fee4575e1760060fbf5d47b1794d63f9509c1a5dcc34ae
LINUX7_URL  := https://cdn.kernel.org/pub/linux/kernel/v7.x/linux-$(LINUX7_VER).tar.xz
OPENSBI_VER := 1.9
OPENSBI_SHA := f6c4985843d6d878b5b511d7d7a930b6b541d3d9305371f2d9780765428f66f4
OPENSBI_URL := https://github.com/riscv-software-src/opensbi/archive/refs/tags/v$(OPENSBI_VER).tar.gz
BUSYBOX_VER := 1.37.0
BUSYBOX_SHA := 3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4
BUSYBOX_URL := https://busybox.net/downloads/busybox-$(BUSYBOX_VER).tar.bz2

# Where fw.S puts the device tree: in memory, past the kernel.
DTB_ADDR := 0x81e00000

# heliodor's checkout, for test/linux/: its kernel config and OpenSBI patches.
HELIODOR ?= ../../heliodor
HL       := $(abspath $(HELIODOR))/test/linux

B       := $(abspath build)
# The version string names who built it; keep this machine out of it.
KMAKE   = $(MAKE) -C $(LINUX) O=$(B)/kbuild ARCH=riscv CROSS_COMPILE=$(LINUX_CROSS) \
          KBUILD_BUILD_USER=build KBUILD_BUILD_HOST=run-heliodor
LINUX   := $(B)/linux-$(LINUX_VER)
BUSYBOX := $(B)/busybox-$(BUSYBOX_VER)
LINUX7  := $(B)/linux-$(LINUX7_VER)
OPENSBI := $(B)/opensbi-$(OPENSBI_VER)
K7MAKE  = $(MAKE) -C $(LINUX7) O=$(B)/kbuild7 ARCH=riscv CROSS_COMPILE=$(LINUX_CROSS) \
          KBUILD_BUILD_USER=build KBUILD_BUILD_HOST=run-heliodor

QEMU ?= qemu-system-riscv64

.PHONY: all clean run-emu
all: linux.elf linux-smp4.elf

# The firmware, the kernel and a device tree in one ELF. NHARTS is how many
# harts the firmware serves; the device tree names the same.
ELF = $(LINUX_CROSS)gcc -march=rv64imac_zicsr_zifencei -mabi=lp64 -nostdlib -static \
	-DDTB_ADDR=$(DTB_ADDR) -Wl,--defsym=DTB_ADDR=$(DTB_ADDR) \
	-DDTB_FILE='"$(B)/$(2).dtb"' -DNHARTS=$(1) $(3) -T link.ld -o $@ fw.S image.S

# The VCU118: one hart at 20 MHz. heliodor has PMP: an S-mode or U-mode
# access that no entry matches faults.
linux.elf: fw.S image.S link.ld $(B)/Image $(B)/heliodor.dtb
	$(call ELF,1,heliodor,-DPMP)

# Four harts at 10 MHz: the fp1.
linux-smp4.elf: fw.S image.S link.ld $(B)/Image $(B)/heliodor-smp4.dtb
	$(call ELF,4,heliodor-smp4,-DPMP)

# linux-smp4.elf's, on QEMU's `virt` machine with four harts: the console is its
# UART, and the exit status ends QEMU. Ctrl-A x leaves.
linux-qemu.elf: fw.S image.S link.ld $(B)/Image $(B)/heliodor-smp4.dtb
	$(call ELF,4,heliodor-smp4,-DQEMU)

# Linux 7.3.9 through OpenSBI fw_dynamic, with AIA: the pre-stage at the
# reset PC, OpenSBI at 0x8010_0000, the kernel at 0x8020_0000, the device tree
# at DTB_ADDR, and tohost and the RTT console in the memory the core does
# not cache (link-sbi.ld). OpenSBI ends the run through tohost.
SBI_ELF = $(LINUX_CROSS)gcc -march=rv64imac_zicsr -mabi=lp64 -nostdlib -static \
	-DDTB_ADDR=$(DTB_ADDR) -Wl,--defsym=DTB_ADDR=$(DTB_ADDR) \
	-DOPENSBI_FILE='"$(B)/opensbi/platform/generic/firmware/fw_dynamic.bin"' \
	-DKERNEL_FILE='"$(B)/Image7"' -DDTB_FILE='"$(1)"' -T link-sbi.ld -o $@ prestage.S image-sbi.S

linux-sbi.elf: prestage.S image-sbi.S link-sbi.ld $(B)/opensbi/platform/generic/firmware/fw_dynamic.bin $(B)/Image7 $(B)/heliodor-sbi.dtb
	$(call SBI_ELF,$(B)/heliodor-sbi.dtb)

run-emu: linux-qemu.elf
	$(QEMU) -machine virt -smp 4 -m 2G -nographic -bios none -kernel $<

$(B)/%.dtb: %.dts
	mkdir -p $(B)
	dtc -I dts -O dtb -o $@ $<

# ---- downloads, checked before they are used ----
$(B)/dl/%:
	mkdir -p $(@D)
	curl -sSfL -o $@.part $(URL)
	echo "$(SHA)  $@.part" | sha256sum -c --quiet
	mv $@.part $@
$(B)/dl/linux-$(LINUX_VER).tar.xz: URL := $(LINUX_URL)
$(B)/dl/linux-$(LINUX_VER).tar.xz: SHA := $(LINUX_SHA)
$(B)/dl/linux-$(LINUX7_VER).tar.xz: URL := $(LINUX7_URL)
$(B)/dl/linux-$(LINUX7_VER).tar.xz: SHA := $(LINUX7_SHA)
$(B)/dl/opensbi-$(OPENSBI_VER).tar.gz: URL := $(OPENSBI_URL)
$(B)/dl/opensbi-$(OPENSBI_VER).tar.gz: SHA := $(OPENSBI_SHA)
$(B)/dl/busybox-$(BUSYBOX_VER).tar.bz2: URL := $(BUSYBOX_URL)
$(B)/dl/busybox-$(BUSYBOX_VER).tar.bz2: SHA := $(BUSYBOX_SHA)

$(LINUX)/Makefile: $(B)/dl/linux-$(LINUX_VER).tar.xz
	tar xf $< -C $(B)
	touch $@
# heliodor's build.sh turns the getrandom vDSO off: at -Os its link fails.
$(LINUX7)/Makefile: $(B)/dl/linux-$(LINUX7_VER).tar.xz
	tar xf $< -C $(B)
	sed -i 's/\(select VDSO_GETRANDOM if .*\)$$/\1 \&\& BROKEN/' $(LINUX7)/arch/riscv/Kconfig
	touch $@
# heliodor's OpenSBI patches, then the RTT console.
$(OPENSBI)/Makefile: $(B)/dl/opensbi-$(OPENSBI_VER).tar.gz opensbi-rtt.patch
	rm -rf $(OPENSBI)
	tar xzf $< -C $(B)
	for p in $(HL)/patches/opensbi-*.patch opensbi-rtt.patch; do patch -d $(OPENSBI) -p1 -s < $$p || exit 1; done
	touch $@
$(BUSYBOX)/Makefile: $(B)/dl/busybox-$(BUSYBOX_VER).tar.bz2
	tar xf $< -C $(B)
	touch $@

# ---- busybox ----
$(B)/busybox/busybox: $(BUSYBOX)/Makefile busybox.config
	mkdir -p $(B)/busybox
	$(MAKE) -C $(BUSYBOX) O=$(B)/busybox defconfig
	sed -n 's/^\(# \)\{0,1\}\(CONFIG_[A-Z0-9_]*\).*/\2/p' busybox.config | \
		while read c; do sed -i "/^\(# \)\{0,1\}$$c[= ]/d" $(B)/busybox/.config; done
	grep '^\(# \)\{0,1\}CONFIG_' busybox.config >> $(B)/busybox/.config
	yes "" | $(MAKE) -C $(B)/busybox oldconfig > /dev/null
	$(MAKE) -C $(B)/busybox CROSS_COMPILE=$(LINUX_CROSS) -j$(JOBS)

# ---- the initramfs: busybox and init, nothing else ----
$(B)/initramfs.list: $(B)/busybox/busybox init
	printf '%s\n' \
		'dir /dev 755 0 0' 'nod /dev/console 600 0 0 c 5 1' \
		'dir /bin 755 0 0' 'dir /sbin 755 0 0' 'dir /usr 755 0 0' \
		'dir /usr/bin 755 0 0' 'dir /usr/sbin 755 0 0' \
		'dir /proc 755 0 0' 'dir /sys 755 0 0' 'dir /tmp 1777 0 0' \
		'file /bin/busybox $(B)/busybox/busybox 755 0 0' \
		'slink /bin/sh busybox 777 0 0' \
		'file /init $(abspath init) 755 0 0' > $@

# ---- the kernel ----
$(B)/Image: $(LINUX)/Makefile kernel.config $(B)/initramfs.list
	mkdir -p $(B)/kbuild
	$(KMAKE) tinyconfig
	cd $(B)/kbuild && $(LINUX)/scripts/kconfig/merge_config.sh -m .config $(abspath kernel.config)
	$(LINUX)/scripts/config --file $(B)/kbuild/.config --set-str INITRAMFS_SOURCE $(B)/initramfs.list
	$(KMAKE) olddefconfig
	$(KMAKE) -j$(JOBS) Image
	cp $(B)/kbuild/arch/riscv/boot/Image $@

# ---- Linux 7.3.9: heliodor's config, and what busybox needs ----
$(B)/Image7: $(LINUX7)/Makefile $(HL)/configs/kernel_base.config $(HL)/configs/kernel.frag kernel-board.frag $(B)/initramfs.list
	mkdir -p $(B)/kbuild7
	cp $(HL)/configs/kernel_base.config $(B)/kbuild7/.config
	$(LINUX7)/scripts/kconfig/merge_config.sh -m -O $(B)/kbuild7 $(B)/kbuild7/.config \
		$(HL)/configs/kernel.frag $(abspath kernel-board.frag)
	$(LINUX7)/scripts/config --file $(B)/kbuild7/.config --set-str INITRAMFS_SOURCE $(B)/initramfs.list
	$(K7MAKE) olddefconfig
	$(K7MAKE) -j$(JOBS) Image
	cp $(B)/kbuild7/arch/riscv/boot/Image $@

# ---- OpenSBI ----
$(B)/opensbi/platform/generic/firmware/fw_dynamic.bin: $(OPENSBI)/Makefile opensbi_defconfig
	$(MAKE) -C $(OPENSBI) O=$(B)/opensbi PLATFORM=generic CROSS_COMPILE=$(LINUX_CROSS) \
		PLATFORM_DEFCONFIG=$(shell realpath --relative-to=$(OPENSBI)/platform/generic/configs opensbi_defconfig) \
		FW_DYNAMIC=y FW_JUMP=n FW_PAYLOAD=n FW_TEXT_START=0x80100000 -j$(JOBS)

clean:
	rm -rf linux.elf linux-smp4.elf linux-qemu.elf linux-sbi.elf $(B)/kbuild $(B)/kbuild7 $(B)/busybox \
		$(B)/Image $(B)/Image7 $(B)/opensbi $(B)/*.dtb $(B)/initramfs.list
