#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::table::boot::{MemoryType, OpenProtocolAttributes, OpenProtocolParams};
use uefi_macros::entry;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::table::boot::SearchType;
use uefi::Identify;

use core::fmt::Write;
use core::panic::PanicInfo;
use kernel::kernel_main;

fn clear_screen(gop: &mut GraphicsOutput, color: u32) {
    let mode = gop.current_mode_info();
    let (width, height) = mode.resolution();
    let stride = mode.stride();
    let framebuffer = gop.frame_buffer().as_mut_ptr() as *mut u32;

    for y in 0..height {
        for x in 0..width {
            let offset = (y * stride + x) as isize;
            unsafe {
                *framebuffer.offset(offset) = color;
            }
        }
    }
}

#[entry]
fn efi_main(handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    let stdout = system_table.stdout();
    stdout.reset(false).unwrap();
    writeln!(system_table.stdout(), "Hello, world!").unwrap();


    let boot_services = system_table.boot_services();

    // grab memory map (needed before ExitBootServices)
    let mut mem_buf = [0u8; 4096 * 4];
    let memory_map = boot_services.memory_map(&mut mem_buf).expect("failed to get memory map");

    let (fb_ptr, fb_size) = unsafe {
        // locate the GOP handle
        let handles = boot_services
            .locate_handle_buffer(SearchType::ByProtocol(&GraphicsOutput::GUID))
            .expect("Failed to locate GOP handles");

        let gop = boot_services
            .open_protocol::<GraphicsOutput>(OpenProtocolParams {
                handle: handles[0],
                agent: handle,
                controller: None
            },
            OpenProtocolAttributes::GetProtocol
            ).expect("failed to open protocol");

        let gop = gop.get_mut().expect("failed to GOP reference");

        clear_screen(gop, 0x003366);

        (gop.frame_buffer().as_mut_ptr() as *mut u32, gop.frame_buffer().size())
    };

    // EXITING BOOT SERVICES
    let (system_table, _runtime_services) = system_table.exit_boot_services();

    unsafe {
        kernel::kernel_main(fb_ptr, fb_size);
    }

    loop {}
}



#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    loop {}
}