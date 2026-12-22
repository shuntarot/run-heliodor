// heliodor's SRAM for the FPGA: block RAM or UltraRAM. The generated model
// (src/core/common/sram_1r1w.veryl) also erases every row when a hart powers
// down (i_erase), and an array with such a write maps only to flip-flops.
// Nothing here powers a hart down, so i_erase is left out. vivado.tcl reads
// this in place of the generated sram_1r1w.sv.
module heliodor_sram_1r1w #(
    parameter int unsigned DEPTH = 1024,
    parameter int unsigned WIDTH = 32
) (
    input  var logic                     clk    ,
    input  var logic                     i_re   ,
    input  var logic [$clog2(DEPTH)-1:0] i_raddr,
    output var logic [WIDTH-1:0]         o_rdata,
    input  var logic                     i_we   ,
    input  var logic [$clog2(DEPTH)-1:0] i_waddr,
    input  var logic [WIDTH-1:0]         i_wdata,
    input  var logic                     i_erase
);
    logic [WIDTH-1:0] mem_q [DEPTH];

    always_ff @(posedge clk) begin
        if (i_re) begin
            o_rdata <= mem_q[i_raddr];
        end
        if (i_we) begin
            mem_q[i_waddr] <= i_wdata;
        end
    end
endmodule
