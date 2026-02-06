// Digital Leveler Project
// Complete the TODO sections to create a tilt indicator using LEDs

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

// Type aliases for LEDs and PWM
type LedPins = (
    PD12<Alternate<PushPull, 2>>, // North LED - TIM4_CH1
    PD13<Alternate<PushPull, 2>>, // East LED - TIM4_CH2  
    PD14<Alternate<PushPull, 2>>, // South LED - TIM4_CH3
    PD15<Alternate<PushPull, 2>>, // West LED - TIM4_CH4
);

type LevelerPwm = Pwm<Timer4, (C1, C2, C3, C4), LedPins>;

// Data structures
pub struct AccelerometerData {
    pub x: f32, pub y: f32, pub z: f32,
}

pub struct TiltAngles {
    pub pitch: f32, // Forward (+) / Backward (-) in degrees
    pub roll: f32,  // Right (+) / Left (-) in degrees
}

// Leveler configuration
struct LevelerConfig {
    threshold_deg: f32,    // Minimum angle to activate LED
    max_angle_deg: f32,    // Angle for full LED brightness
    dead_zone_deg: f32,    // Angle range considered "level"
}

impl LevelerConfig {
    fn default() -> Self {
        Self {
            threshold_deg: 10.0,
            max_angle_deg: 45.0,
            dead_zone_deg: 5.0,
        }
    }
}

// Simple LIS3DSH driver (reuse from previous exercise)
pub struct LIS3DSH<SPI, CS> {
    spi: SPI,
    cs: CS,
}

impl<SPI, CS> LIS3DSH<SPI, CS>
where
    SPI: Transfer<u8>,
    CS: OutputPin,
{
    // Create new LIS3DSH instance and initialize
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
        let x = x_raw as f32 * scale;
        let y = y_raw as f32 * scale;
        let z = z_raw as f32 * scale;
        
        AccelerometerData { x, y, z }
    }
}

#[entry]
fn main() -> ! {
    // TODO: Take ownership of device peripherals
    // let dp = ???.take().unwrap();
    
    // TODO: Configure system clocks
    // Make sure APB2 is available for SPI1
    // let rcc = dp.???.constrain();
    // let clocks = rcc
    //     .cfgr
    //     .use_hse(8.MHz())
    //     .sysclk(168.MHz())
    //     .pclk2(84.MHz())
    //     .freeze();
    
    // TODO: Configure all 4 LEDs for PWM
    // Configure GPIOD pins PD12, PD13, PD14, PD15 as PWM outputs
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
    
    // Initialize leveler configuration
    let config = LevelerConfig::default();
    
    loop {
        // TODO: Read accelerometer data
        // let accel_data = accel.???();
        
        // TODO: Calculate tilt angles
        // let tilt = calculate_tilt_angles(&accel_data);
        
        // TODO: Update LED display based on tilt
        // update_leds_from_tilt(&mut leds, &tilt, &config);
        
        delay.delay_ms(50u16); // 20Hz update rate
    }
}

// TODO: Implement tilt angle calculation
// Convert accelerometer data to pitch and roll angles in degrees
fn calculate_tilt_angles(accel: &AccelerometerData) -> TiltAngles {
    use core::f32::consts::PI;
    
    // Calculate pitch (forward/backward tilt)
    // Use atan2(y, z) and convert to degrees
    // let pitch = ???;
    
    // Calculate roll (left/right tilt)  
    // Use atan2(x, z) and convert to degrees
    // let roll = ???;
    
    TiltAngles { 
        pitch: (accel.y.atan2(accel.z) * 180.0 / PI), // Forward/backward
        roll: (accel.x.atan2(accel.z) * 180.0 / PI),  // Left/right
    }
}

// TODO: Implement LED control based on tilt
fn update_leds_from_tilt(
    leds: &mut LevelerPwm, 
    tilt: &TiltAngles, 
    config: &LevelerConfig
) {
    let max_duty = leds.get_max_duty();
    
    // Calculate LED intensities from tilt angles
    let north_intensity = calculate_intensity(tilt.pitch, config);
    let south_intensity = calculate_intensity(-tilt.pitch, config);
    let east_intensity = calculate_intensity(tilt.roll, config);
    let west_intensity = calculate_intensity(-tilt.roll, config);
    
    // TODO: Set LED brightness using PWM duty cycles
    // Convert intensity (0.0-1.0) to PWM duty cycle
    // leds.set_duty_cycle(&mut [
    //     (max_duty * north_intensity as u16) / 1000,  // North
    //     (max_duty * east_intensity as u16) / 1000,   // East
    //     (max_duty * south_intensity as u16) / 1000,  // South
    //     (max_duty * west_intensity as u16) / 1000,   // West
    // ]);
}

// TODO: Calculate LED intensity from tilt angle
fn calculate_intensity(angle: f32, config: &LevelerConfig) -> f32 {
    // Implement intensity calculation based on angle
    if angle.abs() < config.dead_zone_deg {
        0.0 // Inside dead zone
    } else if angle.abs() < config.threshold_deg {
        0.0 // Below threshold
    } else if angle.abs() >= config.max_angle_deg {
        1.0 // Maximum angle, full brightness
    } else {
        // Linear mapping between threshold and max angle
        // TODO: Calculate normalized intensity
        let normalized = (angle.abs() - config.threshold_deg) 
            / (config.max_angle_deg - config.threshold_deg);
        normalized.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tilt_calculation() {
        // Test level position (should be near 0 degrees)
        let level_data = AccelerometerData { x: 0.0, y: 0.0, z: 1.0 };
        let tilt = calculate_tilt_angles(&level_data);
        
        assert!(tilt.pitch.abs() < 5.0, "Pitch should be near 0° when level");
        assert!(tilt.roll.abs() < 5.0, "Roll should be near 0° when level");
    }
    
    #[test]
    fn test_intensity_calculation() {
        let config = LevelerConfig::default();
        
        // Test dead zone
        let dead_zone_intensity = calculate_intensity(3.0, &config);
        assert_eq!(dead_zone_intensity, 0.0, "Should be 0 in dead zone");
        
        // Test threshold
        let threshold_intensity = calculate_intensity(10.0, &config);
        assert_eq!(threshold_intensity, 0.0, "Should be 0 at threshold");
        
        // Test maximum
        let max_intensity = calculate_intensity(50.0, &config);
        assert_eq!(max_intensity, 1.0, "Should be 1.0 at maximum");
    }
}