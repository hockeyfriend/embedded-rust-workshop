#![no_std]
#![no_main]

use panic_halt as _;

use cortex_m_rt::entry;
use rtt_target::rprintln;
use rtt_target::rtt_init_print;
use stm32f4xx_hal::{
    gpio::GpioExt,
    pac,
    prelude::*,
    spi::{Mode, Phase, Polarity, Spi},
};

// LIS302DL SPI registers
const WHO_AM_I: u8 = 0x0F;
const CTRL_REG1: u8 = 0x20;
const OUT_X: u8 = 0x29;
const OUT_Y: u8 = 0x2B;
const OUT_Z: u8 = 0x2D;

// SPI command bit (read = 1, write = 0)
const READ_CMD: u8 = 0x80;
const WRITE_CMD: u8 = 0x00;

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("Run...");
    let dp = pac::Peripherals::take().unwrap();

    // Configure clocks
    let mut rcc = dp.RCC.constrain();

    // Configure SPI pins (PA5=SCK, PA6=MISO, PA7=MOSI for SPI1)
    let gpioa = dp.GPIOA.split(&mut rcc);
    let gpioe = dp.GPIOE.split(&mut rcc);
    let sck = gpioa.pa5.into_alternate::<5>();
    let miso = gpioa.pa6.into_alternate::<5>();
    let mosi = gpioa.pa7.into_alternate::<5>();

    // Configure CS pin (PE3)
    let mut cs = gpioe.pe3.into_push_pull_output();
    cs.set_high();

    // Create SPI instance
    let mut spi = Spi::new(
        dp.SPI1,
        (Some(sck), Some(miso), Some(mosi)),
        Mode {
            polarity: Polarity::IdleLow,
            phase: Phase::CaptureOnFirstTransition,
        },
        1.MHz(),
        &mut rcc,
    );

    // Test communication with LIS302DL
    let mut who_am = [0u8; 1];
    cs.set_low(); // CS active (low)
    spi.write(&[READ_CMD | WHO_AM_I]).unwrap();
    spi.read(&mut who_am).unwrap();
    cs.set_high(); // CS inactive

    // Initialize LIS302DL (enable X, Y, Z axes, 100Hz data rate)
    cs.set_low();
    spi.write(&[WRITE_CMD | CTRL_REG1, 0x47]).unwrap();
    cs.set_high();

    loop {
        // Read X-axis acceleration
        let mut accel_x = [0u8; 1];
        cs.set_low();
        spi.write(&[READ_CMD | OUT_X]).unwrap();
        spi.read(&mut accel_x).unwrap();
        cs.set_high();

        // Read Y-axis acceleration
        let mut accel_y = [0u8; 1];
        cs.set_low();
        spi.write(&[READ_CMD | OUT_Y]).unwrap();
        spi.read(&mut accel_y).unwrap();
        cs.set_high();

        // Read Z-axis acceleration
        let mut accel_z = [0u8; 1];
        cs.set_low();
        spi.write(&[READ_CMD | OUT_Z]).unwrap();
        spi.read(&mut accel_z).unwrap();
        cs.set_high();

        // Convert to signed 8-bit values (LIS302DL outputs ±2g range)
        let x_g = (accel_x[0] as i8 as f32) / 64.0; // Convert to g
        let y_g = (accel_y[0] as i8 as f32) / 64.0;
        let z_g = (accel_z[0] as i8 as f32) / 64.0;

        // Use sensor data here (e.g., send via UART, control LEDs, etc.)
        rprintln!("Run... [{},{},{}]", x_g, y_g, z_g);

        // Simple delay
        for _ in 0..100_000 {
            cortex_m::asm::nop();
        }
    }
}
