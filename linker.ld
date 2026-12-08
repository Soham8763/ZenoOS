OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)

ENTRY(_start)

PHDRS
{
    text    PT_LOAD    FLAGS((1 << 0) | (1 << 2)) ; /* Execute + Read */
    rodata  PT_LOAD    FLAGS((1 << 2)) ;            /* Read */
    data    PT_LOAD    FLAGS((1 << 1) | (1 << 2)) ; /* Write + Read */
}

SECTIONS
{
    /* Kernel placed in the higher half (last 2GB of 64-bit address space) */
    . = 0xffffffff80000000;

    /* Section boundaries (page-aligned) used by the kernel to build W^X page tables. */
    __kernel_start = .;
    __text_start = .;
    .text : {
        *(.text .text.*)
    } :text

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    __text_end = .;
    __rodata_start = .;

    .rodata : {
        *(.rodata .rodata.*)
    } :rodata

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    __rodata_end = .;
    __data_start = .;

    .data : {
        *(.data .data.*)

        /* Indirect calls (e.g. memset) go through the GOT; it must lie inside the mapped image. */
        *(.got .got.plt)

        . = ALIGN(8);
        KEEP(*(.requests_start_marker))
        KEEP(*(.limine_requests_start))
        KEEP(*(.requests))
        KEEP(*(.limine_requests))
        KEEP(*(.requests_end_marker))
        KEEP(*(.limine_requests_end))

        *(.sdata .sdata.*)
    } :data

    .bss : {
        *(.bss .bss.*)
        *(COMMON)
    } :data

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    __data_end = .;
    __kernel_end = .;

    /DISCARD/ : {
        *(.eh_frame)
        *(.note .note.*)
    }
}
