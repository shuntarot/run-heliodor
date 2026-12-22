// heliodor's SRAM with a write mask, for the FPGA; see sram_1r1w.sv here.
module heliodor_sram_1r1w_wm #(
    parameter  int unsigned DEPTH = 1024,
    parameter  int unsigned WIDTH = 64,
    parameter  int unsigned UNIT  = 8,
    localparam int unsigned WM_W  = WIDTH / UNIT
) (
    input  var logic                     clk    ,
    input  var logic                     i_re   ,
    input  var logic [$clog2(DEPTH)-1:0] i_raddr,
    output var logic [WIDTH-1:0]         o_rdata,
    input  var logic                     i_we   ,
    input  var logic [$clog2(DEPTH)-1:0] i_waddr,
    input  var logic [WIDTH-1:0]         i_wdata,
    input  var logic [WM_W-1:0]          i_wmask,
    input  var logic                     i_erase
);
    logic [WIDTH-1:0] mem_q [DEPTH];

    always_ff @(posedge clk) begin
        if (i_re) begin
            o_rdata <= mem_q[i_raddr];
        end
        if (i_we) begin
            for (int k = 0; k < WM_W; k++) begin
                if (i_wmask[k]) begin
                    mem_q[i_waddr][k*UNIT+:UNIT] <= i_wdata[k*UNIT+:UNIT];
                end
            end
        end
    end
endmodule
