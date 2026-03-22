// Force VGA text mode 80x25 by writing to VGA registers
pub fn init_vga_text_mode() {
    unsafe {
        // Set VGA to text mode 80x25 (mode 0x03)
        // Write to VGA misc output register
        core::arch::asm!(
            "mov dx, 0x3C2",
            "mov al, 0x67",
            "out dx, al",
            options(nostack, preserves_flags)
        );

        // Reset sequencer
        core::arch::asm!(
            "mov dx, 0x3C4",
            "mov al, 0x00",
            "out dx, al",
            "inc dx",
            "mov al, 0x03",
            "out dx, al",
            options(nostack, preserves_flags)
        );

        // Enable text mode via attribute controller
        core::arch::asm!(
            "mov dx, 0x3DA",
            "in al, dx",
            "mov dx, 0x3C0",
            "mov al, 0x30",
            "out dx, al",
            "mov al, 0x0C",
            "out dx, al",
            options(nostack, preserves_flags)
        );
    }
}
