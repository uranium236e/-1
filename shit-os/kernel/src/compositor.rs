use crate::framebuffer::FRAMEBUFFER;
use crate::mouse::MOUSE_STATE;
use spin::Mutex;
use alloc::vec::Vec;

pub static COMPOSITOR: Mutex<Compositor> = Mutex::new(Compositor::new());

pub struct Window {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub title_color: u32,
    pub bg_color: u32,
    pub dragging: bool,
    pub drag_offset_x: i32,
    pub drag_offset_y: i32,
}

pub struct Compositor {
    windows: Vec<Window>,
    bg_color: u32,
    taskbar_color: u32,
    needs_redraw: bool,
}

impl Compositor {
    pub const fn new() -> Self {
        Compositor {
            windows: Vec::new(),
            bg_color: 0,
            taskbar_color: 0,
            needs_redraw: true,
        }
    }

    pub fn init(&mut self) {
        let fb = FRAMEBUFFER.lock();
        self.bg_color = fb.rgb(30, 30, 40);
        self.taskbar_color = fb.rgb(20, 20, 30);
        drop(fb);

        // Create initial windows
        self.add_window(200, 150, 600, 400);
        self.add_window(400, 250, 500, 350);
    }

    pub fn add_window(&mut self, x: i32, y: i32, width: usize, height: usize) {
        let fb = FRAMEBUFFER.lock();
        let window = Window {
            x,
            y,
            width,
            height,
            title_color: fb.rgb(60, 60, 70),
            bg_color: fb.rgb(40, 40, 50),
            dragging: false,
            drag_offset_x: 0,
            drag_offset_y: 0,
        };
        self.windows.push(window);
        self.needs_redraw = true;
    }

    pub fn handle_mouse(&mut self) {
        let mouse = MOUSE_STATE.lock();
        let mx = mouse.x;
        let my = mouse.y;
        let left_down = mouse.left_button;
        drop(mouse);

        // Check if starting drag on title bar
        if left_down {
            for i in (0..self.windows.len()).rev() {
                let win = &mut self.windows[i];
                if !win.dragging {
                    // Check if click is in title bar
                    if mx >= win.x && mx < win.x + win.width as i32
                        && my >= win.y && my < win.y + 30
                    {
                        win.dragging = true;
                        win.drag_offset_x = mx - win.x;
                        win.drag_offset_y = my - win.y;
                        
                        // Move to front
                        let window = self.windows.remove(i);
                        self.windows.push(window);
                        self.needs_redraw = true;
                        break;
                    }
                }
            }
        }

        // Update dragging windows
        for win in &mut self.windows {
            if win.dragging {
                if left_down {
                    win.x = mx - win.drag_offset_x;
                    win.y = my - win.drag_offset_y;
                    self.needs_redraw = true;
                } else {
                    win.dragging = false;
                }
            }
        }
    }

    pub fn render(&mut self) {
        if !self.needs_redraw { return; }
        self.needs_redraw = false;

        let mut fb = FRAMEBUFFER.lock();
        let width = fb.width();
        let height = fb.height();

        // Clear background
        fb.clear(self.bg_color);

        // Draw taskbar
        let taskbar_height = 40;
        fb.fill_rect(0, height - taskbar_height, width, taskbar_height, self.taskbar_color);

        let accent = fb.rgb(100, 150, 255);
        fb.fill_rect(10, height - taskbar_height + 5, 80, 30, accent);

        // Draw windows
        for win in &self.windows {
            let close_btn = fb.rgb(200, 50, 50);
            
            // Window background
            fb.fill_rect(win.x as usize, win.y as usize, win.width, win.height, win.bg_color);
            // Title bar
            fb.fill_rect(win.x as usize, win.y as usize, win.width, 30, win.title_color);
            // Close button
            fb.fill_rect((win.x + win.width as i32 - 35) as usize, (win.y + 5) as usize, 30, 20, close_btn);
        }

        // Draw mouse cursor
        let mouse = MOUSE_STATE.lock();
        let mx = mouse.x as usize;
        let my = mouse.y as usize;
        drop(mouse);

        let cursor_color = fb.rgb(255, 255, 255);
        // Simple arrow cursor
        for i in 0..12 {
            fb.put_pixel(mx, my + i, cursor_color);
            if i < 8 {
                fb.put_pixel(mx + i / 2, my + i, cursor_color);
            }
        }
    }

    pub fn request_redraw(&mut self) {
        self.needs_redraw = true;
    }
}
