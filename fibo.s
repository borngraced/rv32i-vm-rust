.global _start

_start:
    li t0, 6          # 1. Number of Fibonacci numbers to generate (loop limit)
    li t1, 0          # 2. First Fibonacci number (F0 = 0)
    li t2, 1          # 3. Second Fibonacci number (F1 = 1)
    li t3, 0x100      # 4. Starting destination RAM address for results
    
    # Store the first two hardcoded values VM's RAM
    sw t1, 0(t3)      # 5. Store 0 at RAM[0x100]
    sw t2, 4(t3)      # 6. Store 1 at RAM[0x104]
    addi t3, t3, 8    # 7. Move memory pointer forward by 8 bytes

fib_loop:
    beq t0, zero, done # 8. If loop limit reaches 0, jump to 'done'
    
    add t4, t1, t2    # 9. Calculate next number: F(n) = F(n-1) + F(n-2)
    sw t4, 0(t3)      # 10. Store the new number into RAM[t3]
    
    mv t1, t2         # 11. Shift values: old F(n-1) becomes new F(n-2)
    mv t4, t2         # 12. Note: 'mv' is an assembler pseudo-instruction
    mv t2, t4         # 13. shift values: new calculated number becomes F(n-1)
    
    addi t3, t3, 4    # 14. Move memory pointer forward by 4 bytes for next number
    addi t0, t0, -1   # 15. Decrement loop counter by 1
    j fib_loop        # 16. Jump back to start of the loop

done:
    j done            # 17. Infinite loop at exit

