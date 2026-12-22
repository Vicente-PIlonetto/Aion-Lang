# QEMU loads the kernel and starts it at `boot`, as the note tells it (the "PVH" way). The
# processor is then in 32-bit mode without paging. This turns on 64-bit mode, which needs
# paging, and calls `kernel_main` with a stack.

    .section .note.pvh, "a", @note
    .align 4
    .long 4                         # length of the name
    .long 4                         # length of the value
    .long 18                        # the address to start at, in 32 bits
    .asciz "Xen"
    .long boot

    .section .text.boot, "ax"
    .code32
    .global boot
boot:
    cli
    cld
    movl $stack_top, %esp

    # Each address up to 1 GiB leads to itself, in 512 pages of 2 MiB.
    movl $level_3, %eax
    orl $3, %eax
    movl %eax, level_4
    movl $level_2, %eax
    orl $3, %eax
    movl %eax, level_3
    xorl %ecx, %ecx
1:
    movl %ecx, %eax
    shll $21, %eax
    orl $0x83, %eax
    movl %eax, level_2(, %ecx, 8)
    incl %ecx
    cmpl $512, %ecx
    jne 1b

    movl $level_4, %eax
    movl %eax, %cr3
    movl %cr4, %eax
    orl $0x20, %eax                 # large addresses in the tables
    movl %eax, %cr4
    movl $0xC0000080, %ecx
    rdmsr
    orl $0x100, %eax                # 64-bit mode
    wrmsr
    movl %cr0, %eax
    orl $0x80000001, %eax           # paging and protection
    movl %eax, %cr0
    lgdt segments_pointer
    ljmp $8, $long_mode

    .code64
long_mode:
    movw $16, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    movw %ax, %fs
    movw %ax, %gs
    movabsq $stack_top, %rsp
    xorl %ebp, %ebp
    call kernel_main
2:
    hlt
    jmp 2b

    .section .rodata
    .align 8
segments:
    .quad 0
    .quad 0x00AF9A000000FFFF        # code, 64 bits
    .quad 0x00CF92000000FFFF        # data
segments_pointer:
    .word segments_pointer - segments - 1
    .long segments

    .section .bss
    .align 4096
level_4:
    .skip 4096
level_3:
    .skip 4096
level_2:
    .skip 4096
    .skip 65536
stack_top:

    .section .note.GNU-stack, "", @progbits
