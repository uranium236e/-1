use core::alloc::{GlobalAlloc, Layout};
use spin::Mutex;

const HEAP_SIZE: usize = 1024 * 1024; // 1 MiB
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

struct BumpAllocator {
    next: usize,
}

impl BumpAllocator {
    const fn new() -> Self {
        BumpAllocator { next: 0 }
    }
}

unsafe impl GlobalAlloc for Locked<BumpAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut allocator = self.lock();
        let align = layout.align();
        let size = layout.size();

        let start = (allocator.next + align - 1) & !(align - 1);
        let end = start + size;

        if end > HEAP_SIZE {
            core::ptr::null_mut()
        } else {
            allocator.next = end;
            HEAP.as_mut_ptr().add(start)
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocator doesn't free
    }
}

struct Locked<T> {
    inner: Mutex<T>,
}

impl<T> Locked<T> {
    const fn new(inner: T) -> Self {
        Locked { inner: Mutex::new(inner) }
    }

    fn lock(&self) -> spin::MutexGuard<'_, T> {
        self.inner.lock()
    }
}

#[global_allocator]
static ALLOCATOR: Locked<BumpAllocator> = Locked::new(BumpAllocator::new());
