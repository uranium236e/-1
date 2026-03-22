use core::fmt;
use spin::Mutex;

// We'll use a simple approach without the volatile crate for minimal deps
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

pub struct Writer {
    col: usize,
    row: usize,
    color: u8, // fg | (bg << 4)
}

impl Writer {
    pub const fn new() -> Self {
        Writer {
            col: 0,
            row: 0,
            color: (Color::Black as u8) << 4 | (Color::LightGray as u8),
        }
    }

    pub fn set_color(&mut self, fg: Color, bg: Color) {
        self.color = (bg as u8) << 4 | (fg as u8);
    }

    fn write_byte_at(&self, row: usize, col: usize, byte: u8) {
        let offset = (row * VGA_WIDTH + col) * 2;
        unsafe {
            VGA_BUFFER.add(offset).write_volatile(byte);
            VGA_BUFFER.add(offset + 1).write_volatile(self.color);
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.newline(),
            b'\r' => { self.col = 0; }
            byte => {
                if self.col >= VGA_WIDTH {
                    self.newline();
                }
                self.write_byte_at(self.row, self.col, byte);
                self.col += 1;
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.col > 0 {
            self.col -= 1;
            self.write_byte_at(self.row, self.col, b' ');
        }
    }

    fn newline(&mut self) {
        self.col = 0;
        if self.row < VGA_HEIGHT - 1 {
            self.row += 1;
        } else {
            self.scroll();
        }
    }

    fn scroll(&mut self) {
        for row in 1..VGA_HEIGHT {
            for col in 0..VGA_WIDTH {
                let src = ((row * VGA_WIDTH + col) * 2) as isize;
                let dst = (((row - 1) * VGA_WIDTH + col) * 2) as isize;
                unsafe {
                    let ch = VGA_BUFFER.offset(src).read_volatile();
                    let attr = VGA_BUFFER.offset(src + 1).read_volatile();
                    VGA_BUFFER.offset(dst).write_volatile(ch);
                    VGA_BUFFER.offset(dst + 1).write_volatile(attr);
                }
            }
        }
        // Clear last row
        for col in 0..VGA_WIDTH {
            self.write_byte_at(VGA_HEIGHT - 1, col, b' ');
        }
        self.row = VGA_HEIGHT - 1;
    }

    pub fn clear(&mut self) {
        for row in 0..VGA_HEIGHT {
            for col in 0..VGA_WIDTH {
                self.write_byte_at(row, col, b' ');
            }
        }
        self.col = 0;
        self.row = 0;
    }

    pub fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_str(s);
        Ok(())
    }
}

pub static WRITER: Mutex<Writer> = Mutex::new(Writer::new());

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    WRITER.lock().write_fmt(args).unwrap();
}
