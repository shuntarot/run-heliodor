# Merged after heliodor's test/linux/configs/kernel_base.config and
# kernel.frag: what a busybox shell and benchmark runs need, which heliodor's
# own /init does not.
CONFIG_DEVTMPFS=y
CONFIG_PROC_FS=y
CONFIG_BINFMT_SCRIPT=y
CONFIG_MULTIUSER=y
CONFIG_FUTEX=y
CONFIG_EPOLL=y
CONFIG_SIGNALFD=y
CONFIG_TIMERFD=y
CONFIG_EVENTFD=y
CONFIG_POSIX_TIMERS=y
CONFIG_FILE_LOCKING=y
CONFIG_UNIX98_PTYS=y
# The tick runs on wall-clock time, so at the board's 20 MHz it costs 50 to
# 100 times what it does on a chip at 1 to 2 GHz. 100 Hz, as the Linux 6.6
# build (heliodor's config has 250).
# CONFIG_HZ_250 is not set
CONFIG_HZ_100=y
# The RERI banks are not in this SoC (RERI_EN is 0).
# CONFIG_HELIODOR_RERI is not set
