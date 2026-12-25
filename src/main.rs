#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(blog_os::test_runner)] //test step defined
#![reexport_test_harness_main = "test_main"]

use blog_os::memory::{self, BootInfoFrameAllocator};
use blog_os::println;
use bootloader::{entry_point, BootInfo};
use core::panic::PanicInfo;
use x86_64::structures::paging::{FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB};
use x86_64::VirtAddr;

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    blog_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    blog_os::test_panic_handler(info);
}

// entry_point! generates the real `_start` and checks the signature of kernel_main
entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    println!("Hello World{}", "!");

    blog_os::init();

    // The bootloader maps all physical memory starting at this virtual address
    println!(
        "Physical memory offset: {:#x}",
        boot_info.physical_memory_offset
    );

    // Only the regions marked `Usable` are free for the kernel to use
    for region in boot_info.memory_map.iter() {
        println!(
            "{:#x} - {:#x} {:?}",
            region.range.start_addr(),
            region.range.end_addr(),
            region.region_type
        );
    }

    let offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(offset) };
    let mut frames = unsafe { BootInfoFrameAllocator::new(&boot_info.memory_map) };

    // Map an unused virtual page to a free frame, then check that it works
    let page: Page<Size4KiB> = Page::containing_address(VirtAddr::new(0x4444_4444_0000));
    let frame = frames.allocate_frame().expect("no free frames");
    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;
    unsafe {
        mapper
            .map_to(page, frame, flags, &mut frames)
            .expect("map_to failed")
            .flush();

        let ptr: *mut u64 = page.start_address().as_mut_ptr();
        ptr.write_volatile(0xcafe);
        println!("Read back: {:#x}", ptr.read_volatile());
    }

    #[cfg(test)]
    test_main();

    println!("It didn't crash!");
    blog_os::hlt_loop();
}
