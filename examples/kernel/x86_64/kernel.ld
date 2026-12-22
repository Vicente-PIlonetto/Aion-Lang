/* Where each part of the kernel goes in memory. */
ENTRY(boot)

PHDRS
{
    code PT_LOAD FLAGS(5);
    constants PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
    note PT_NOTE FLAGS(4);
}

SECTIONS
{
    . = 1M;
    .text : { *(.text.boot) *(.text .text.*) } :code
    . = ALIGN(4096);
    .note.pvh : { KEEP(*(.note.pvh)) } :constants :note
    .rodata : { *(.rodata .rodata.*) } :constants
    . = ALIGN(4096);
    .data : { *(.data .data.*) } :data
    .bss : { *(.bss .bss.*) *(COMMON) } :data
    /DISCARD/ : { *(.comment) *(.eh_frame) *(.note.GNU-stack) }
}
