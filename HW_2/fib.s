# clang -no-pie fib.s -o fib
# ./fib

.section .rodata
msg:
    .string "result: %lu\n"

.text
.global main
main:
    subq $8, %rsp

    movq $10, %rdi
    call fibonacci

    leaq msg(%rip), %rdi
    movq %rax, %rsi
    movb $0, %al
    call printf

    addq $8, %rsp

    ret

fibonacci:
    movq %rdi, %rbx     # counter
    movq $0, %rdi       # F(n - 2)
    movq $1, %rsi       # F(n - 1)
    movq %rdi, %rax

    jmp .L_loop_start
    ret

.L_loop_start:
    cmpq $0, %rbx       # compare counter with 0
    jle .L_loop_end     # if counter <= 0, exit loop
    
    addq %rsi, %rax     # F(n) = F(n - 1) + F(n - 2)
    movq %rdi, %rsi     # F(n - 1) becomes F(n - 2)
    movq %rax, %rdi     # F(n) becomes F(n - 1)
    
    decq %rbx           # decrement counter

    jmp .L_loop_start

.L_loop_end:
    ret