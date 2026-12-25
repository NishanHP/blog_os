#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(blog_os::test_runner)] //test step defined
#![reexport_test_harness_main = "test_main"]

use blog_os::println;
use bootloader::{entry_point, BootInfo};
use core::panic::PanicInfo;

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

    #[cfg(test)]
    test_main();

    println!("It didn't crash!");
    blog_os::hlt_loop();
}
