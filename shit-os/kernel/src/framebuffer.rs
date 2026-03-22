use spin::Mutex;

#[repr(C)]
struct FramebufferInfo {
    addr: u64,
    width: u32,
    height: u32,
    stride: u32,
    pixel_format: u32,
}

pub struct Framebuffer {
    addr: *mut u32,
    width: usize,
    height: usize,
    stride: usize,
    is_bgr: bool,
}

unsafe impl Send for Framebuffer {}

impl Framebuffer {
    pub const fn new() -> Self {
        Framebuffer {
            addr: core::ptr::null_mut(),
            width: 0,
            height: 0,
            stride: 0,
            is_bgr: false,
        }
    }

    pub fn init(&mut self) {
        let info = unsafe { &*(0x8000 as *const FramebufferInfo) };
        self.addr = info.addr as *mut u32;
        self.width = info.width as usize;
        self.height = info.height as usize;
        self.stride = info.stride as usize;
        self.is_bgr = info.pixel_format == 1;
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    pub fn put_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x >= self.width || y >= self.height { return; }
        let offset = y * self.stride + x;
        unsafe {
            self.addr.add(offset).write_volatile(color);
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        for dy in 0..h {
            for dx in 0..w {
                self.put_pixel(x + dx, y + dy, color);
            }
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.fill_rect(0, 0, self.width, self.height, color);
    }

    pub fn rgb(&self, r: u8, g: u8, b: u8) -> u32 {
        if self.is_bgr {
            (b as u32) << 16 | (g as u32) << 8 | (r as u32)
        } else {
            (r as u32) << 16 | (g as u32) << 8 | (b as u32)
        }
    }
}

pub static FRAMEBUFFER: Mutex<Framebuffer> = Mutex::new(Framebuffer::new());
