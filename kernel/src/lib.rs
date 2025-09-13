#![no_std]
#![no_main]

mod memory;

pub fn kernel_main(framebuffer: *mut u32, fb_size: usize) -> ! {
    unsafe {
        for i in 0..(fb_size / 4) {
            *framebuffer.add(i) = 0x00FF00; // Fill with green
        }
    }

    use x86_64::VirtAddr;

    let physical_memory_offset = VirtAddr::new(0);
    let mut mapper = unsafe { memory::init(physical_memory_offset) };
    let mut frame_allocator = memory::DummyFrameAllocator;

    memory::create_example_mapping(&mut mapper, &mut frame_allocator);

    let ptr = 0x1000 as *mut u64;
    unsafe {
        *ptr = 0x_f021_f077_f065_f04e;
    }

    loop {}
}