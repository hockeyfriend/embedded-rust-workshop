// Accelerometer Compass Project
// Complete the TODO sections to create a compass using LEDs

#![no_std]
#![no_main]

use panic_halt as _;

use stm32f4xx_hal::{
    gpio::{gpiod::{PD12, PD13, PD14, PD15}, Alternate, PushPull},
    pwm::{Pins, Pwm, C1, C2, C3, C4},
    prelude::*,
    stm32,
    timer::{Timer, Delay},
    hal::{blocking::spi::Transfer, digital::v2::OutputPin},
    gpio::{gpioa::{PA4, PA5, PA6, PA7}, Input},
    spi::{Spi, Mode, Phase, Polarity},
};

use cortex_m_rt::entry;
use nb::block;

// Type aliases
type LedPins = (
    PD12<Alternate<PushPull, 2>>, // North LED
    PD13<Alternate<PushPull, 2>>, // East LED
    PD14<Alternate<PushPull, 2>>, // South LED
    PD15<Alternate<PushPull, 2>>, // West LED
);

type CompassPwm = Pwm<Timer4, (C1, C2, C3, C4), LedPins>;

// Direction enum for 8 compass directions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompassDirection {
    Flat,       // Board is flat
    North,      // 0°
    Northeast,  // 45°
    East,       // 90°
    Southeast,  // 135°
    South,      // 180°
    Southwest,  // 225°
    West,       // 270°
    Northwest,  // 315°
}

// Data structures
pub struct AccelerometerData {
    pub x: f32, pub y: f32, pub z: f32,
}

// Simplified LIS3DSH driver (reuse from previous exercises)
pub struct LIS3DSH<SPI, CS> {
    spi: SPI,
    cs: CS,
}

impl<SPI, CS> LIS3DSH<SPI, CS>
where
    SPI: Transfer<u8>,
    CS: OutputPin,
{
    pub fn new(mut spi: SPI, mut cs: CS) -> Self {
        let mut lis3dsh = LIS3DSH { spi, cs };
        
        // Initialize sensor
        lis3dsh.write_register(0x20, 0x77); // 100Hz, all axes enabled
        lis3dsh.write_register(0x24, 0x00); // ±2g range
        
        // Verify device ID
        let device_id = lis3dsh.read_register(0x0F);
        assert!(device_id == 0x3F);
        
        lis3dsh
    }
    
    fn read_register(&mut self, address: u8) -> u8 {
        let mut write_buffer = [address | 0x80, 0x00];
        let mut read_buffer = [0u8; 2];
        
        self.cs.set_low().unwrap();
        block!(self.spi.transfer(&mut write_buffer, &mut read_buffer)).unwrap();
        self.cs.set_high().unwrap();
        
        read_buffer[1]
    }
    
    fn write_register(&mut self, address: u8, data: u8) {
        let write_buffer = [address & 0x7F, data];
        let mut read_buffer = [0u8; 2];
        
        self.cs.set_low().unwrap();
        block!(self.spi.transfer(&mut write_buffer, &mut read_buffer)).unwrap();
        self.cs.set_high().unwrap();
    }
    
    fn read_axis(&mut self, low_address: u8) -> i16 {
        let low = self.read_register(low_address);
        let high = self.read_register(low_address + 1);
        ((high as i16) << 8) | (low as i16)
    }
    
    pub fn read_acceleration(&mut self) -> AccelerometerData {
        let x_raw = self.read_axis(0x28);
        let y_raw = self.read_axis(0x2A);
        let z_raw = self.read_axis(0x2C);
        
        let scale = 0.001f32; // ±2g range
        AccelerometerData {
            x: x_raw as f32 * scale,
            y: y_raw as f32 * scale,
            z: z_raw as f32 * scale,
        }
    }
}

#[entry]
fn main() -> ! {
    // TODO: Take ownership of device peripherals
    // let dp = ???.take().unwrap();
    
    // TODO: Configure system clocks
    // let rcc = dp.???.constrain();
    // let clocks = rcc
    //     .cfgr
    //     .use_hse(8.MHz())
    //     .sysclk(168.MHz())
    //     .pclk2(84.MHz())
    //     .freeze();
    
    // TODO: Configure all 4 LEDs for PWM
    // let gpiod = dp.???.split();
    // let led_pins = (
    //     gpiod.pd12.into_alternate_push_pull(), // North
    //     gpiod.pd13.into_alternate_push_pull(), // East
    //     gpiod.pd14.into_alternate_push_pull(), // South
    //     gpiod.pd15.into_alternate_push_pull(), // West
    // );
    
    // TODO: Configure Timer4 for 4-channel PWM
    // let timer = Timer::new(dp.TIM4, &clocks);
    // let mut leds = timer.???(led_pins, &mut Some(1.kHz()));
    // leds.enable();
    
    // TODO: Configure SPI1 for accelerometer
    // let gpioa = dp.GPIOA.split();
    // let sclk = gpioa.pa5.into_alternate_push_pull();
    // let miso = gpioa.pa6;
    // let mosi = gpioa.pa7.into_alternate_push_pull();
    // let cs = gpioa.pa4.into_push_pull_output();
    
    // let spi = Spi::spi1(
    //     dp.SPI1,
    //     (sclk, miso, mosi),
    //     Mode {
    //         polarity: Polarity::IdleLow,
    //         phase: Phase::CaptureOnSecondTransition,
    //     },
    //     1.mhz(),
    //     &clocks,
    // );
    
    // TODO: Initialize accelerometer
    // let mut accel = LIS3DSH::new(spi, cs);
    
    // TODO: Create delay for timing control
    // let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    loop {
        // TODO: Read accelerometer data
        // let accel_data = accel.???();
        
        // TODO: Calculate compass direction from X/Y axes
        // let direction = calculate_direction(&accel_data);
        
        // TODO: Update LED display based on direction
        // update_compass_leds(&mut leds, direction);
        
        delay.delay_ms(100u16); // 10Hz update rate
    }
}

// TODO: Implement compass direction calculation
fn calculate_direction(accel: &AccelerometerData) -> CompassDirection {
    use core::f32::consts::PI;
    
    // TODO: Check if board is tilted enough for direction
    // Board should be vertical (Z-axis negative) for reliable compass
    // if accel.z > -0.5 {
    //     return CompassDirection::??;
    // }
    
    // TODO: Calculate angle from X/Y acceleration
    // Use atan2(y, x) to get angle from East (0°)
    // let angle = accel.y.atan2(accel.x) * 180.0 / PI;
    
    // TODO: Check if acceleration magnitude is sufficient
    // let magnitude = (accel.x * accel.x + accel.y * accel.y).sqrt();
    // if magnitude < 0.3 {
    //     return CompassDirection::??;
    // }
    
    // TODO: Normalize angle to 0-360 degrees for mapping
    // let normalized = if angle < 0.0 { angle + 360.0 } else { angle };
    
    // TODO: Map angle to compass direction (45° sectors)
    // match normalized {
    //     0.0..=22.5 | 337.5..=360.0 => CompassDirection::East,
    //     22.5..=67.5 => CompassDirection::???,
    //     67.5..=112.5 => CompassDirection::???,
    //     112.5..=157.5 => CompassDirection::???,
    //     157.5..=202.5 => CompassDirection::???,
    //     202.5..=247.5 => CompassDirection::???,
    //     247.5..=292.5 => CompassDirection::???,
    //     292.5..=337.5 => CompassDirection::???,
    //     _ => CompassDirection::Flat,
    // }
    
    // Calculate angle from X/Y (0° = East)
    let angle = accel.y.atan2(accel.x) * 180.0 / PI;
    let magnitude = (accel.x * accel.x + accel.y * accel.y).sqrt();
    
    if magnitude < 0.3 {
        return CompassDirection::Flat;
    }
    
    // Normalize angle to 0-360 degrees
    let normalized = if angle < 0.0 { angle + 360.0 } else { angle };
    
    match normalized {
        0.0..=22.5 | 337.5..=360.0 => CompassDirection::East,
        22.5..=67.5 => CompassDirection::Northeast,
        67.5..=112.5 => CompassDirection::North,
        112.5..=157.5 => CompassDirection::Northwest,
        157.5..=202.5 => CompassDirection::West,
        202.5..=247.5 => CompassDirection::Southwest,
        247.5..=292.5 => CompassDirection::South,
        292.5..=337.5 => CompassDirection::Southeast,
        _ => CompassDirection::Flat,
    }
}

// TODO: Implement LED control for compass directions
fn update_compass_leds(leds: &mut CompassPwm, direction: CompassDirection) {
    let max_duty = leds.get_max_duty();
    
    // TODO: Clear all LEDs first
    // leds.set_duty_cycle(&mut [0, 0, 0, 0]);
    
    // TODO: Set LEDs based on direction
    // Single LEDs for cardinal directions
    // Two LEDs for diagonal directions (80% intensity)
    // let (north, east, south, west) = match direction {
    //     CompassDirection::Flat => (0, 0, 0, 0),
    //     CompassDirection::North => (max_duty, 0, 0, 0),
    //     CompassDirection::Northeast => (max_duty * 80 / 100, max_duty * 80 / 100, 0, 0),
    //     CompassDirection::East => (0, max_duty, 0, 0),
    //     // TODO: Complete the rest...
    //     _ => (0, 0, 0, 0),
    // };
    
    // TODO: Apply LED duty cycles
    // leds.set_duty_cycle(&mut [north, east, south, west]);
    
    let (north, east, south, west) = match direction {
        CompassDirection::Flat => (0, 0, 0, 0),
        CompassDirection::North => (max_duty, 0, 0, 0),
        CompassDirection::Northeast => (max_duty * 80 / 100, max_duty * 80 / 100, 0, 0),
        CompassDirection::East => (0, max_duty, 0, 0),
        CompassDirection::Southeast => (0, 0, max_duty * 80 / 100, max_duty * 80 / 100),
        CompassDirection::South => (0, 0, max_duty, 0),
        CompassDirection::Southwest => (max_duty * 80 / 100, 0, max_duty * 80 / 100, 0),
        CompassDirection::West => (0, 0, 0, max_duty),
        CompassDirection::Northwest => (max_duty * 80 / 100, 0, 0, max_duty * 80 / 100),
    };
    
    leds.set_duty_cycle(&mut [north, east, south, west]);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_direction_calculation() {
        // Test east direction (positive X)
        let east_data = AccelerometerData { x: 0.7, y: 0.0, z: -0.7 };
        let east_direction = calculate_direction(&east_data);
        assert_eq!(east_direction, CompassDirection::East);
        
        // Test north direction (positive Y)
        let north_data = AccelerometerData { x: 0.0, y: 0.7, z: -0.7 };
        let north_direction = calculate_direction(&north_data);
        assert_eq!(north_direction, CompassDirection::North);
        
        // Test flat position
        let flat_data = AccelerometerData { x: 0.0, y: 0.0, z: 1.0 };
        let flat_direction = calculate_direction(&flat_data);
        assert_eq!(flat_direction, CompassDirection::Flat);
    }
    
    #[test]
    fn test_diagonal_directions() {
        // Test northeast direction
        let ne_data = AccelerometerData { x: 0.5, y: 0.5, z: -0.7 };
        let ne_direction = calculate_direction(&ne_data);
        assert_eq!(ne_direction, CompassDirection::Northeast);
    }
}