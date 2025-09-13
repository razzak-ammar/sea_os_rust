use x86_64:: {
    structures::paging::{
        PageTable, OffsetPageTable, Page, PhysFrame, Mapper, FrameAllocator, Size4KiB
    },
    VirtAddr, PhysAddr
};
use x86_64::structures::paging::PageTableFlags;

// unsafe since caller must guarantee that the complete physical memory
// is mapped to virtual memory at the passed `physical_memory_offset`
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
    let level_4_table = active_level_4_table(physical_memory_offset);
    OffsetPageTable::new(level_4_table, physical_memory_offset)
}

unsafe fn active_level_4_table(physical_memory_offset: VirtAddr) -> &'static mut PageTable {
    use x86_64::registers::control::Cr3;

    let (level_4_table_frame, _) = Cr3::read();

    let phys = level_4_table_frame.start_address();
    let virt = physical_memory_offset + phys.as_u64();
    let page_table_ptr: *mut PageTable = virt.as_mut_ptr();

    &mut *page_table_ptr
}

// A frame allocator that uses the UEFI memory map
#[derive(Debug, Clone, Copy)]
pub struct BootInfoFrameAllocator {
    memory_map: &'static [uefi::table::boot::MemoryDescriptor],
    next: usize,
}

impl BootInfoFrameAllocator {
    // create FrameAllocator from memory map
    pub unsafe fn init(memory_map: &'static [uefi::table::boot::MemoryDescriptor]) -> Self {
        BootInfoFrameAllocator {
            memory_map,
            next: 0,
        }
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame> {
        while self.next < self.memory_map.len() {
            let desc = self.memory_map[self.next];
            self.next += 1;

            if desc.ty == uefi::table::boot::MemoryType::CONVENTIONAL {
                let addr = desc.phys_start;
                return Some(PhysFrame::containing_address(PhysAddr::new(addr)));
            }
        }

        None
    }
}