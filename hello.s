.global _start

_start:
    li t0, 10       # 1. Load immediate value 10 into register t0 (x5)
    li t1, 20       # 2. Load immediate value 20 into register t1 (x6)
    add t2, t0, t1  # 3. Add t0 and t1, store result in t2 (x7 becomes 30)

loop:
    beq t2, t2, loop # 4. If t2 == t2, jump back to 'loop' (infinite loop)
