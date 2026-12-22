// heliodor's clock gate for the FPGA: the clock passes through. heliodor's
// gated domains are correct with their clocks running (src/core/common/
// clk_gate.veryl), and a gate in logic would put the clock on fabric routes.
// vivado.tcl reads this in place of the generated clk_gate.sv.
module heliodor_clk_gate (
    input  var logic clk  ,
    input  var logic i_en ,
    output var logic o_clk
);
    assign o_clk = clk;
endmodule
