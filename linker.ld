ENTRY(_start)
SECTIONS
{
    . = 0x40000000;
    .text : { *(.text._start) *(.text*) }
    .rodata : { *(.rodata*) }
    .data : { *(.data*) }
    .bss : { *(.bss*) }
    . = ALIGN(16);
    . += 0x10000;
    _stack_top = .;
}
