use crate::{print, println};
use crate::vga::{WRITER, Color};

const MAX_CMD_LEN: usize = 256;

pub struct Shell {
    buf: [u8; MAX_CMD_LEN],
    len: usize,
}

impl Shell {
    pub const fn new() -> Self {
        Shell {
            buf: [0u8; MAX_CMD_LEN],
            len: 0,
        }
    }

    pub fn init(&mut self) {
        WRITER.lock().set_color(Color::LightGreen, Color::Black);
        println!("  _____ _     _ _    ___  ____  ");
        println!(" / ____| |   (_) |  / _ \\/ ___| ");
        println!("| (___ | |__  _| |_| | | \\___ \\ ");
        println!(" \\___ \\| '_ \\| | __| | | |___) |");
        println!(" ____) | | | | | |_| |_| |___/ |");
        println!("|_____/|_| |_|_|\\__|\\___/|____/ ");
        println!();
        WRITER.lock().set_color(Color::LightGray, Color::Black);
        println!("ShitOS v0.1.0 - Because someone had to make it.");
        println!("Type 'help' for available commands.");
        println!();
        self.prompt();
    }

    fn prompt(&self) {
        WRITER.lock().set_color(Color::LightCyan, Color::Black);
        print!("shit> ");
        WRITER.lock().set_color(Color::White, Color::Black);
    }

    pub fn handle_char(&mut self, c: char) {
        match c {
            '\n' | '\r' => {
                println!();
                let cmd = core::str::from_utf8(&self.buf[..self.len]).unwrap_or("");
                self.execute(cmd);
                self.len = 0;
                self.prompt();
            }
            '\x08' | '\x7f' => {
                // backspace
                if self.len > 0 {
                    self.len -= 1;
                    WRITER.lock().backspace();
                }
            }
            c if !c.is_control() => {
                if self.len < MAX_CMD_LEN - 1 {
                    self.buf[self.len] = c as u8;
                    self.len += 1;
                    print!("{}", c);
                }
            }
            _ => {}
        }
    }

    fn execute(&self, input: &str) {
        let input = input.trim();
        let mut parts = input.splitn(2, ' ');
        let cmd = parts.next().unwrap_or("");
        let args = parts.next().unwrap_or("");

        match cmd {
            "" => {}
            "help" => self.cmd_help(),
            "echo" => println!("{}", args),
            "clear" => WRITER.lock().clear(),
            "version" => println!("ShitOS v0.1.0 (kernel built with Rust, no_std)"),
            "uname" => println!("ShitOS shit-kernel x86_64"),
            "color" => self.cmd_color(args),
            "halt" => self.cmd_halt(),
            "reboot" => self.cmd_reboot(),
            _ => {
                WRITER.lock().set_color(Color::LightRed, Color::Black);
                println!("Unknown command: '{}'. Type 'help'.", cmd);
                WRITER.lock().set_color(Color::White, Color::Black);
            }
        }
    }

    fn cmd_help(&self) {
        WRITER.lock().set_color(Color::Yellow, Color::Black);
        println!("Available commands:");
        WRITER.lock().set_color(Color::LightGray, Color::Black);
        println!("  help             - Show this help");
        println!("  echo <text>      - Print text");
        println!("  clear            - Clear the screen");
        println!("  version          - Show OS version");
        println!("  uname            - System info");
        println!("  color <fg> <bg>  - Set colors (0-15)");
        println!("  halt             - Halt the CPU");
        println!("  reboot           - Reboot the system");
    }

    fn cmd_color(&self, args: &str) {
        let mut parts = args.split_whitespace();
        let fg = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(7);
        let bg = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
        let fg_color = num_to_color(fg);
        let bg_color = num_to_color(bg);
        WRITER.lock().set_color(fg_color, bg_color);
        println!("Color set to fg={} bg={}", fg, bg);
    }

    fn cmd_halt(&self) -> ! {
        println!("Halting. Goodbye.");
        loop {
            unsafe { core::arch::asm!("hlt"); }
        }
    }

    fn cmd_reboot(&self) -> ! {
        println!("Rebooting...");
        // Pulse the keyboard controller reset line
        unsafe {
            // Wait for keyboard buffer to be empty
            loop {
                let status: u8;
                core::arch::asm!("in al, 0x64", out("al") status);
                if status & 0x02 == 0 { break; }
            }
            core::arch::asm!("out 0x64, al", in("al") 0xFEu8);
        }
        loop { unsafe { core::arch::asm!("hlt"); } }
    }
}

fn num_to_color(n: u8) -> Color {
    match n & 0xF {
        0  => Color::Black,
        1  => Color::Blue,
        2  => Color::Green,
        3  => Color::Cyan,
        4  => Color::Red,
        5  => Color::Magenta,
        6  => Color::Brown,
        7  => Color::LightGray,
        8  => Color::DarkGray,
        9  => Color::LightBlue,
        10 => Color::LightGreen,
        11 => Color::LightCyan,
        12 => Color::LightRed,
        13 => Color::Pink,
        14 => Color::Yellow,
        _  => Color::White,
    }
}
