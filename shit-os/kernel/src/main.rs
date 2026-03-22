#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod vga;
mod cli;
mod interrupts;
mod gdt;
mod serial;
mod vga_init;
mod framebuffer;
mod mouse;
mod compositor;
mod allocator;

extern crate alloc;

use core::panic::PanicInfo;
use spin::Mutex;
use cli::Shell;

pub static SHELL: Mutex<Shell> = Mutex::new(Shell::new());

#[no_mangle]
pub extern "C" fn _start() -> ! {
    serial::init();
    serial_println!("kernel: _start");

    framebuffer::FRAMEBUFFER.lock().init();
    serial_println!("kernel: framebuffer initialized");

    gdt::init();
    serial_println!("kernel: gdt ok");
    
    interrupts::init();
    serial_println!("kernel: interrupts ok");

    mouse::init();
    serial_println!("kernel: mouse initialized");

    // Set initial mouse position to center
    {
        let fb = framebuffer::FRAMEBUFFER.lock();
        let mut mouse = mouse::MOUSE_STATE.lock();
        mouse.x = (fb.width() / 2) as i32;
        mouse.y = (fb.height() / 2) as i32;
    }
    serial_println!("kernel: mouse position set");

    serial_println!("kernel: about to init compositor...");
    compositor::COMPOSITOR.lock().init();
    serial_println!("kernel: compositor initialized");

    serial_println!("kernel: ShitOS compositor running");
    serial_println!("kernel: Drag windows by their title bars!");

    loop {
        compositor::COMPOSITOR.lock().render();
        x86_64::instructions::interrupts::enable_and_hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("PANIC: {}", info);
    use crate::vga::{WRITER, Color};
    WRITER.lock().set_color(Color::White, Color::Red);
    crate::println!("\n[KERNEL PANIC] {}", info);
    loop {
        unsafe { core::arch::asm!("hlt"); }
    }
}
