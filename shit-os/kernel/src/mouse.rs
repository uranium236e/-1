use spin::Mutex;

pub static MOUSE_STATE: Mutex<MouseState> = Mutex::new(MouseState::new());

pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub left_button: bool,
    pub right_button: bool,
    cycle: u8,
    bytes: [u8; 3],
}

impl MouseState {
    pub const fn new() -> Self {
        MouseState {
            x: 0,
            y: 0,
            left_button: false,
            right_button: false,
            cycle: 0,
            bytes: [0; 3],
        }
    }

    pub fn process_packet(&mut self, byte: u8, screen_width: i32, screen_height: i32) {
        self.bytes[self.cycle as usize] = byte;
        self.cycle += 1;

        if self.cycle == 3 {
            self.cycle = 0;

            let flags = self.bytes[0];
            let dx = self.bytes[1] as i32;
            let dy = self.bytes[2] as i32;

            // Apply sign extension
            let dx = if flags & 0x10 != 0 { dx - 256 } else { dx };
            let dy = if flags & 0x20 != 0 { dy - 256 } else { dy };

            self.x += dx;
            self.y -= dy; // Invert Y

            // Clamp to screen
            if self.x < 0 { self.x = 0; }
            if self.y < 0 { self.y = 0; }
            if self.x >= screen_width { self.x = screen_width - 1; }
            if self.y >= screen_height { self.y = screen_height - 1; }

            self.left_button = flags & 0x01 != 0;
            self.right_button = flags & 0x02 != 0;
        }
    }
}

pub fn init() {
    unsafe {
        // Enable auxiliary device
        wait_write();
        outb(0x64, 0xA8);

        // Get compaq status
        wait_write();
        outb(0x64, 0x20);
        wait_read();
        let mut status = inb(0x60);

        // Enable IRQ12
        status |= 0x02;
        status &= !0x20;

        wait_write();
        outb(0x64, 0x60);
        wait_write();
        outb(0x60, status);

        // Use default settings
        write_mouse(0xF6);
        read_mouse();

        // Enable data reporting
        write_mouse(0xF4);
        read_mouse();
    }
}

unsafe fn wait_write() {
    for _ in 0..100000 {
        if inb(0x64) & 0x02 == 0 { return; }
    }
}

unsafe fn wait_read() {
    for _ in 0..100000 {
        if inb(0x64) & 0x01 != 0 { return; }
    }
}

unsafe fn write_mouse(cmd: u8) {
    wait_write();
    outb(0x64, 0xD4);
    wait_write();
    outb(0x60, cmd);
}

unsafe fn read_mouse() -> u8 {
    wait_read();
    inb(0x60)
}

unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nostack, preserves_flags));
}

unsafe fn inb(port: u16) -> u8 {
    let ret: u8;
    core::arch::asm!("in al, dx", out("al") ret, in("dx") port, options(nostack, preserves_flags));
    ret
}
