# Directives for synthesis. With the default ones the design does not route
# on the VCU118: too many signals in too small an area. The fp1, with four
# harts across its three SLRs, takes the same ones.
set SYNTH_DIRECTIVE    AlternateRoutability
set OPT_DIRECTIVE      Explore
set PLACE_DIRECTIVE    SSI_SpreadLogic_high
set PHYS_OPT_DIRECTIVE AggressiveExplore
set ROUTE_DIRECTIVE    AlternateCLBRouting

# FPGA versions of heliodor's generated modules (vivado/): the clock gate
# becomes a wire, and the SRAMs lose the power-down erase, so they map to
# block RAM. This file runs as syn/user.tcl in hns/<dir>/syn.
foreach name {clk_gate sram_1r1w sram_1r1w_wm} {
    set gen [get_files -quiet */src/core/common/$name.sv]
    if {[llength $gen] != 1} { error "$name.sv: expected one generated file, got '$gen'" }
    remove_files $gen
    read_verilog -sv [file normalize ../../../vivado/$name.sv]
}

# One L2 data bank is a 1 Mbit array, past the size synthesis takes by
# default (Synth 8-4556).
set_param synth.elaboration.rodinMoreOptions {rt::set_parameter var_size_limit 4194304}
