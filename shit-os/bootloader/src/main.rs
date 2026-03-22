#![no_std]
#![no_main]

extern crate alloc;

use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileInfo};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::table::boot::{AllocateType, MemoryType, OpenProtocolAttributes, OpenProtocolParams};
use uefi::Identify;

#[repr(C)]
struct FramebufferInfo {
    addr: u64,
    width: u32,
    height: u32,
    stride: u32,
    pixel_format: u32, // 0=RGB, 1=BGR
}

#[repr(C, packed)]
struct Elf64Header {
    magic:       [u8; 4],
    class:       u8,
    _pad:        [u8; 11],
    _e_type:     u16,
    _e_machine:  u16,
    _e_version:  u32,
    e_entry:     u64,
    e_phoff:     u64,
    _e_shoff:    u64,
    _e_flags:    u32,
    _e_ehsize:   u16,
    e_phentsize: u16,
    e_phnum:     u16,
    _rest:       [u8; 6],
}

#[repr(C, packed)]
struct Elf64Phdr {
    p_type:   u32,
    _p_flags: u32,
    p_offset: u64,
    p_vaddr:  u64,
    _p_paddr: u64,
    p_filesz: u64,
    p_memsz:  u64,
    _p_align: u64,
}

const PT_LOAD: u32 = 1;
const SCRATCH_ADDR: u64 = 0x0200_0000;
const SCRATCH_PAGES: usize = 4096;
const FB_INFO_ADDR: u64 = 0x8000; // Pass framebuffer info to kernel here

#[entry]
fn efi_main(image: Handle, mut st: SystemTable<Boot>) -> Status {
    uefi_services::init(&mut st).expect("init");

    {
        let o = st.stdout();
        o.clear().unwrap();
        o.output_string(cstr16!("ShitOS Bootloader\r\n")).unwrap();
        o.output_string(cstr16!("Initializing graphics...\r\n")).unwrap();
    }

    // Get GOP framebuffer info
    let fb_info = {
        let gop_handle = st.boot_services()
            .locate_handle_buffer(uefi::table::boot::SearchType::ByProtocol(&GraphicsOutput::GUID))
            .expect("No GOP")[0];

        let mut gop = unsafe {
            st.boot_services().open_protocol::<GraphicsOutput>(
                OpenProtocolParams { handle: gop_handle, agent: image, controller: None },
                OpenProtocolAttributes::GetProtocol,
            ).expect("open GOP")
        };

        let mode = gop.current_mode_info();
        let mut fb = gop.frame_buffer();

        FramebufferInfo {
            addr: fb.as_mut_ptr() as u64,
            width: mode.resolution().0 as u32,
            height: mode.resolution().1 as u32,
            stride: mode.stride() as u32,
            pixel_format: match mode.pixel_format() {
                PixelFormat::Rgb => 0,
                PixelFormat::Bgr => 1,
                _ => 1,
            },
        }
    };

    {
        let o = st.stdout();
        o.output_string(cstr16!("Loading kernel...\r\n")).unwrap();
    }

    let fs_handle = {
        let bt = st.boot_services();
        bt.locate_handle_buffer(uefi::table::boot::SearchType::ByProtocol(
            &SimpleFileSystem::GUID,
        ))
        .expect("locate SFS")[0]
    };

    let kernel_size = {
        let bt = st.boot_services();
        let mut fs = unsafe {
            bt.open_protocol::<SimpleFileSystem>(
                OpenProtocolParams { handle: fs_handle, agent: image, controller: None },
                OpenProtocolAttributes::GetProtocol,
            ).expect("open SFS")
        };
        let mut root = fs.open_volume().expect("open volume");
        let fh = root
            .open(cstr16!("kernel.bin"), FileMode::Read, FileAttribute::empty())
            .expect("open kernel.bin");
        let mut file = match fh.into_type().expect("type") {
            uefi::proto::media::file::FileType::Regular(f) => f,
            _ => panic!("not a file"),
        };
        let mut ibuf = [0u8; 512];
        let info = file.get_info::<FileInfo>(&mut ibuf).expect("info");
        let size = info.file_size() as usize;

        bt.allocate_pages(
            AllocateType::Address(SCRATCH_ADDR),
            MemoryType::LOADER_DATA,
            SCRATCH_PAGES,
        ).expect("alloc scratch");

        let buf = unsafe { core::slice::from_raw_parts_mut(SCRATCH_ADDR as *mut u8, size) };
        file.read(buf).expect("read");
        size
    };

    let buf = unsafe { core::slice::from_raw_parts(SCRATCH_ADDR as *const u8, kernel_size) };
    let hdr = unsafe { &*(buf.as_ptr() as *const Elf64Header) };

    assert!(&hdr.magic == b"\x7fELF", "bad ELF magic");
    assert!(hdr.class == 2, "not ELF64");

    let entry     = hdr.e_entry;
    let phoff     = hdr.e_phoff as usize;
    let phnum     = hdr.e_phnum as usize;
    let phentsize = hdr.e_phentsize as usize;

    for i in 0..phnum {
        let phdr = unsafe {
            &*(buf.as_ptr().add(phoff + i * phentsize) as *const Elf64Phdr)
        };
        if phdr.p_type != PT_LOAD { continue; }

        let filesz = phdr.p_filesz as usize;
        let memsz  = phdr.p_memsz  as usize;
        let vaddr  = phdr.p_vaddr;
        let offset = phdr.p_offset as usize;

        if memsz == 0 { continue; }

        let pages = (memsz + 0xFFF) / 0x1000;
        let _ = st.boot_services()
            .allocate_pages(AllocateType::Address(vaddr), MemoryType::LOADER_DATA, pages);

        let dst = unsafe { core::slice::from_raw_parts_mut(vaddr as *mut u8, memsz) };
        dst[..filesz].copy_from_slice(&buf[offset..offset + filesz]);
        for b in &mut dst[filesz..] { *b = 0; }
    }

    // Write framebuffer info to fixed address for kernel
    unsafe {
        let fb_info_ptr = FB_INFO_ADDR as *mut FramebufferInfo;
        fb_info_ptr.write(fb_info);
    }

    {
        let o = st.stdout();
        o.output_string(cstr16!("Jumping to kernel...\r\n")).unwrap();
    }

    let (_rt, _mm) = st.exit_boot_services();

    let kernel_entry: extern "C" fn() -> ! =
        unsafe { core::mem::transmute(entry as *const ()) };
    kernel_entry();
}
