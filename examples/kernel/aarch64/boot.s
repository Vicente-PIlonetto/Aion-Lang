// QEMU loads the kernel and starts it at `boot`, already in 64-bit mode.

    .section .text.boot, "ax"
    .global boot
boot:
    adrp x0, stack_top
    add x0, x0, :lo12:stack_top
    mov sp, x0
    mov x29, xzr
    mov x30, xzr
    bl kernel_main
1:
    wfi
    b 1b

    .section .bss
    .align 4
    .skip 65536
stack_top:

    .section .note.GNU-stack, "", @progbits
