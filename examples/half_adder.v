// Example: Half Adder
// Basic Verilog module for testing syntax highlighting

module half_adder (
    input wire a,
    input wire b,
    output wire sum,
    output wire carry
);
    
    // XOR gate for sum
    assign sum = a ^ b;
    
    // AND gate for carry
    assign carry = a & b;
    
endmodule

// Full Adder using two half adders
module full_adder (
    input wire a,
    input wire b,
    input wire cin,
    output wire sum,
    output wire cout
);
    
    wire sum1, carry1, carry2;
    
    // First half adder
    half_adder ha1 (
        .a(a),
        .b(b),
        .sum(sum1),
        .carry(carry1)
    );
    
    // Second half adder
    half_adder ha2 (
        .a(sum1),
        .b(cin),
        .sum(sum),
        .carry(carry2)
    );
    
    // Output carry
    assign cout = carry1 | carry2;
    
endmodule

// Testbench
module testbench;
    reg a, b, cin;
    wire sum, cout;
    
    // Instantiate full adder
    full_adder fa (
        .a(a),
        .b(b),
        .cin(cin),
        .sum(sum),
        .cout(cout)
    );
    
    // Test cases
    initial begin
        $display("Testing Full Adder");
        $monitor("a=%b b=%b cin=%b | sum=%b cout=%b", a, b, cin, sum, cout);
        
        // Test all combinations
        a = 0; b = 0; cin = 0; #10;
        a = 0; b = 0; cin = 1; #10;
        a = 0; b = 1; cin = 0; #10;
        a = 0; b = 1; cin = 1; #10;
        a = 1; b = 0; cin = 0; #10;
        a = 1; b = 0; cin = 1; #10;
        a = 1; b = 1; cin = 0; #10;
        a = 1; b = 1; cin = 1; #10;
        
        $finish;
    end
    
endmodule
