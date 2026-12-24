# clang -no-pie sum.s -o sum
# ./sum

.section .rodata
msg_add:
    .string "add result: %qd\n"
msg_addq_wrapping:
    .string "add wrapping result: %qd\n"
msg_addq_saturating:
    .string "add saturating result: %lu\n"

.text
.global main
main:
    subq $8, %rsp

    # add
    mov $18446744073709551615, %rdi     # first argument
    mov $456, %rsi                      # second argument
    call add

    leaq msg_add(%rip), %rdi
    movq %rax, %rsi
    movb $0, %al
    call printf

    # addq_wrapping
    mov $18446744073709551615, %rdi     # first argument
    mov $101, %rsi                      # second argument
    call addq_wrapping

    leaq msg_addq_wrapping(%rip), %rdi
    movq %rax, %rsi
    movb $0, %al
    call printf

    # addq_saturating
    movq $10000000000000000000, %rdi     # first argument
    movq $10000000000000000000, %rsi     # second argument
    call addq_saturating

    leaq msg_addq_saturating(%rip), %rdi
    movq %rax, %rsi
    movb $0, %al
    call printf

    addq $8, %rsp

    ret

add:
    addq %rdi, %rsi
    movq %rsi, %rax
    ret

# add_u8_checked: I have no idea how to implement this yet

addq_wrapping:
    leaq (%rdi, %rsi), %rax
    ret

addq_saturating:
    movq %rdi, %rax
    addq %rsi, %rax
    jc   returnq_max
    ret

returnq_max:
    movq $18446744073709551615, %rax
    ret