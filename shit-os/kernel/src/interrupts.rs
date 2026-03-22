use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};
use pic8259::ChainedPics;
use spin::{Mutex, Once};
use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};
use crate::println;
use crate::SHELL;
use crate::mouse::{MOUSE_STATE};
use crate::compositor::COMPOSITOR;
use crate::framebuffer::FRAMEBUFFER;

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

pub static PICS: Mutex<ChainedPics> = Mutex::new(unsafe {
    ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET)
});

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer    = PIC_1_OFFSET,
    Keyboard = PIC_1_OFFSET + 1,
    Mouse    = PIC_2_OFFSET + 4, // IRQ12
}

static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable::new();

pub fn init() {
    unsafe {
        IDT.breakpoint.set_handler_fn(breakpoint_handler);
        IDT.double_fault.set_handler_fn(double_fault_handler);
        IDT.page_fault.set_handler_fn(page_fault_handler);
        IDT[InterruptIndex::Timer as u8].set_handler_fn(timer_handler);
        IDT[InterruptIndex::Keyboard as u8].set_handler_fn(keyboard_handler);
        IDT[InterruptIndex::Mouse as u8].set_handler_fn(mouse_handler);
        IDT.load();

        PICS.lock().initialize();
        x86_64::instructions::interrupts::enable();
    }
}

extern "x86-interrupt" fn breakpoint_handler(frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAKPOINT\n{:#?}", frame);
}

extern "x86-interrupt" fn double_fault_handler(frame: InterruptStackFrame, _error_code: u64) -> ! {
    panic!("EXCEPTION: DOUBLE FAULT\n{:#?}", frame);
}

extern "x86-interrupt" fn page_fault_handler(
    frame: InterruptStackFrame,
    err: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;
    println!("EXCEPTION: PAGE FAULT");
    println!("Accessed Address: {:?}", Cr2::read());
    println!("Error Code: {:?}", err);
    println!("{:#?}", frame);
    loop { unsafe { core::arch::asm!("hlt"); } }
}

extern "x86-interrupt" fn timer_handler(_frame: InterruptStackFrame) {
    unsafe { PICS.lock().notify_end_of_interrupt(InterruptIndex::Timer as u8); }
}

extern "x86-interrupt" fn keyboard_handler(_frame: InterruptStackFrame) {
    static KB: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> = Mutex::new(
        Keyboard::new(ScancodeSet1::new(), layouts::Us104Key, HandleControl::Ignore),
    );

    let mut kb = KB.lock();
    let scancode: u8 = unsafe {
        let val: u8;
        core::arch::asm!("in al, 0x60", out("al") val);
        val
    };

    if let Ok(Some(key_event)) = kb.add_byte(scancode) {
        if let Some(key) = kb.process_keyevent(key_event) {
            if let DecodedKey::Unicode(c) = key {
                SHELL.lock().handle_char(c);
            }
        }
    }

    unsafe { PICS.lock().notify_end_of_interrupt(InterruptIndex::Keyboard as u8); }
}


extern "x86-interrupt" fn mouse_handler(_frame: InterruptStackFrame) {
    use crate::serial_println;
    
    let byte: u8 = unsafe {
        let val: u8;
        core::arch::asm!("in al, 0x60", out("al") val);
        val
    };

    serial_println!("mouse: byte={:02x}", byte);

    let (width, height) = {
        let fb = FRAMEBUFFER.lock();
        (fb.width() as i32, fb.height() as i32)
    };

    MOUSE_STATE.lock().process_packet(byte, width, height);
    COMPOSITOR.lock().handle_mouse();
    COMPOSITOR.lock().request_redraw();

    unsafe { PICS.lock().notify_end_of_interrupt(InterruptIndex::Mouse as u8); }
}
