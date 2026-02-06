// Toolchain setup verification
// This is a minimal embedded project to verify your toolchain works

#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::rprintln;
use rtt_target::rtt_init_print;

#[entry]
fn main() -> ! {
    // If this compiles and flashes, your toolchain is working!
    let mut counter = 0;
    rtt_init_print!();
    rprintln!("Hello, world!");
    loop {
        // Simple counter increment
        counter += 1;

        // Add a small delay to prevent CPU from running at 100%
        cortex_m::asm::delay(1_000_000);
    }
}
