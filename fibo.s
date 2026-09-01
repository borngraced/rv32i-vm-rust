.global _start

.section .text
_start:
    # Initialize configuration
    li   t0, 10           # Number of Fibonacci elements to generate (N)
    li   t3, 256          # Base memory pointer to store results (0x100)

    # Initialize sequence base cases
    li   t1, 0            # F(0) = 0
    li   t2, 1            # F(1) = 1

    # Store base cases to memory
    sw   t1, 0(t3)        # Store F(0) at 0x100
    sw   t2, 4(t3)        # Store F(1) at 0x104
    addi t3, t3, 8        # Advance pointer by 2 words (8 bytes)
    addi t0, t0, -2       # We already handled 2 elements

fib_loop:
    # Check if loop is finished
    beqz t0, done         # If t0 == 0, jump to done

    # Calculate next element
    add  t4, t1, t2       # t4 = F(n-1) + F(n-2)
    sw   t4, 0(t3)        # Store the new element to memory

    # Shift registers for next iteration
    mv   t1, t2           # F(n-2) becomes the old F(n-1)
    mv   t2, t4           # F(n-1) becomes the new calculated sum (t4)

    # Update loop states
    addi t3, t3, 4        # Advance memory pointer by 4 bytes (1 word)
    addi t0, t0, -1       # Decrement counter
    j    fib_loop         # Repeat loop

done:
    ebreak               # Halt execution (Opcode: 0x73) [1, 2]

