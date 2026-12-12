# clang -no-pie hello.s -o hello
# ./hello

.section .rodata
msg:
    .string "Hello, world!\n"

.text
.global main
main:
    subq $8, %rsp

    leaq msg(%rip), %rdi
    movb $0, %al
    call printf

    addq $8, %rsp

    ret