/* Where each part of the kernel goes. The memory of this machine starts at 1 GiB, and QEMU
 * puts a description of the machine at its start. */
ENTRY(boot)

SECTIONS
{
    . = 0x40080000;
    .text : { *(.text.boot) *(.text .text.*) }
    . = ALIGN(4096);
    .rodata : { *(.rodata .rodata.*) }
    . = ALIGN(4096);
    .data : { *(.data .data.*) }
    .bss : { *(.bss .bss.*) *(COMMON) }
    /DISCARD/ : { *(.comment) *(.eh_frame) *(.note.GNU-stack) }
}
