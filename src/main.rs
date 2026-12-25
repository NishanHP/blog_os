#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(blog_os::test_runner)] //test step defined
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use blog_os::allocator;
use blog_os::memory::{self, BootInfoFrameAllocator};
use blog_os::println;
use bootloader::{entry_point, BootInfo};
use core::panic::PanicInfo;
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

    allocator::init_heap(&mut mapper, &mut frames).expect("heap setup failed");

    // Try the heap: one single value, then a Vec that grows while the kernel runs
    let boxed = Box::new(41);
    println!("Box value {} at {:p}", boxed, boxed);

    let mut numbers: Vec<u64> = Vec::new();
    for i in 0..500 {
        numbers.push(i);
    }
    println!("Vec sum {} at {:p}", numbers.iter().sum::<u64>(), numbers.as_ptr());

    #[cfg(test)]
    test_main();

    println!("It didn't crash!");
    blog_os::hlt_loop();
}
