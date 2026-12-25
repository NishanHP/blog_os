use linked_list_allocator::LockedHeap;
use x86_64::structures::paging::mapper::MapToError;
use x86_64::structures::paging::{FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB};
use x86_64::VirtAddr;

// The heap is a fixed range of virtual addresses. Any unused range would work.
pub const HEAP_START: usize = 0x4444_4444_0000;
pub const HEAP_SIZE: usize = 100 * 1024; // 100 KiB = 25 pages

// Rust calls this allocator for every Box, Vec, String and so on.
// It starts empty, so allocating before 'init_heap' has run will fail.
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

// Maps every page of the heap to a free frame, then gives the range to the allocator.
// Call this only once.
pub fn init_heap(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    let heap_start = VirtAddr::new(HEAP_START as u64);
    let heap_end = heap_start + HEAP_SIZE - 1u64; // address of the last byte
    let first_page = Page::containing_address(heap_start);
    let last_page = Page::containing_address(heap_end);

    // No USER_ACCESSIBLE flag, so only the kernel can touch these pages
    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

    for page in Page::range_inclusive(first_page, last_page) {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }

    // Must come after the mapping, because the allocator writes into the heap itself
    unsafe {
        ALLOCATOR.lock().init(HEAP_START as *mut u8, HEAP_SIZE);
    }

    Ok(())
}
