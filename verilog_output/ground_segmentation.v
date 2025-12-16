

module top(clock,reset,valid_in,r_in,z_in,valid_out,is_ground);
    
    // Module arguments
    input wire  clock;
    input wire  reset;
    input wire  valid_in;
    input wire signed [15:0] r_in;
    input wire signed [15:0] z_in;
    output reg  valid_out;
    output reg  is_ground;
    
    // Stub signals
    reg signed [15:0] r_prev$d;
    wire signed [15:0] r_prev$q;
    reg  r_prev$clock;
    reg signed [15:0] z_prev$d;
    wire signed [15:0] z_prev$q;
    reg  z_prev$clock;
    reg  stage1_valid$d;
    wire  stage1_valid$q;
    reg  stage1_valid$clock;
    reg signed [15:0] delta_r$d;
    wire signed [15:0] delta_r$q;
    reg  delta_r$clock;
    reg signed [15:0] delta_z$d;
    wire signed [15:0] delta_z$q;
    reg  delta_z$clock;
    
    // Sub module instances
    top$r_prev r_prev(
        .d(r_prev$d),
        .q(r_prev$q),
        .clock(r_prev$clock)
    );
    top$z_prev z_prev(
        .d(z_prev$d),
        .q(z_prev$q),
        .clock(z_prev$clock)
    );
    top$stage1_valid stage1_valid(
        .d(stage1_valid$d),
        .q(stage1_valid$q),
        .clock(stage1_valid$clock)
    );
    top$delta_r delta_r(
        .d(delta_r$d),
        .q(delta_r$q),
        .clock(delta_r$clock)
    );
    top$delta_z delta_z(
        .d(delta_z$d),
        .q(delta_z$q),
        .clock(delta_z$clock)
    );
    
    // Update code
    always @(*) begin
        r_prev$clock = clock;
        z_prev$clock = clock;
        stage1_valid$clock = clock;
        delta_r$clock = clock;
        delta_z$clock = clock;
        r_prev$d = r_prev$q;
        z_prev$d = z_prev$q;
        stage1_valid$d = 1'b0;
        delta_r$d = delta_r$q;
        delta_z$d = delta_z$q;
        valid_out = 1'b0;
        is_ground = 1'b0;
        if (reset) begin
            r_prev$d = 32'h0;
            z_prev$d = 32'h0;
            stage1_valid$d = 1'b0;
            delta_r$d = 32'h0;
            delta_z$d = 32'h0;
        end
        else begin
            if (valid_in) begin
                r_prev$d = r_in;
                z_prev$d = z_in;
                if (r_in > r_prev$q) begin
                    delta_r$d = r_in - r_prev$q;
                end
                else begin
                    delta_r$d = r_prev$q - r_in;
                end
                if (z_in > z_prev$q) begin
                    delta_z$d = z_in - z_prev$q;
                end
                else begin
                    delta_z$d = z_prev$q - z_in;
                end
                stage1_valid$d = 1'b1;
            end
            if (stage1_valid$q) begin
                valid_out = 1'b1;
                if (((delta_z$q * 32'h64) < (delta_r$q * 32'h11)) & (delta_z$q < 32'hc8)) begin
                    is_ground = 1'b1;
                end
                else begin
                    is_ground = 1'b0;
                end
            end
        end
    end
    
endmodule // top


module top$delta_r(d,q,clock);
    
    // Module arguments
    input wire signed [15:0] d;
    output reg signed [15:0] q;
    input wire  clock;
    
    // Update code (custom)
    initial begin
       q = 16'h0;
    end
    
    always @(posedge clock) begin
       q <= d;
    end
          
endmodule // top$delta_r


module top$delta_z(d,q,clock);
    
    // Module arguments
    input wire signed [15:0] d;
    output reg signed [15:0] q;
    input wire  clock;
    
    // Update code (custom)
    initial begin
       q = 16'h0;
    end
    
    always @(posedge clock) begin
       q <= d;
    end
          
endmodule // top$delta_z


module top$r_prev(d,q,clock);
    
    // Module arguments
    input wire signed [15:0] d;
    output reg signed [15:0] q;
    input wire  clock;
    
    // Update code (custom)
    initial begin
       q = 16'h0;
    end
    
    always @(posedge clock) begin
       q <= d;
    end
          
endmodule // top$r_prev


module top$stage1_valid(d,q,clock);
    
    // Module arguments
    input wire  d;
    output reg  q;
    input wire  clock;
    
    // Update code (custom)
    initial begin
       q = 1'h0;
    end
    
    always @(posedge clock) begin
       q <= d;
    end
          
endmodule // top$stage1_valid


module top$z_prev(d,q,clock);
    
    // Module arguments
    input wire signed [15:0] d;
    output reg signed [15:0] q;
    input wire  clock;
    
    // Update code (custom)
    initial begin
       q = 16'h0;
    end
    
    always @(posedge clock) begin
       q <= d;
    end
          
endmodule // top$z_prev
