# clang -nostartfiles -nostdlib -static hello_v2.s -o hello2
# ./hello2

.section .rodata
msg:
    .ascii "Hello, world!\n"

.text
.globl _start
_start:
    # stdout("Hello, world!\n")
    mov $1, %rax
    mov $1, %rdi
    mov $msg, %rsi
    mov $14, %edx
    syscall

    # exit 0
    mov $60, %rax
    xor %rdi, %rdi
    syscall