// Breathing LED Project
// Complete the TODO sections to create a smooth breathing LED effect

#![no_std]
#![no_main]

use panic_halt as _;

use stm32f4xx_hal::{
    gpio::{gpiob::PB6, Alternate, PushPull},
    pwm::{Pins, Pwm, C1},
    prelude::*,
    stm32,
    timer::{Timer, Delay},
};

use cortex_m_rt::entry;

// Type aliases for PWM channel
type LedPwmPin = PB6<Alternate<PushPull, 2>>; // TIM4_CH1
type LedPwmChannel = Pwm<Timer4, C1, LedPwmPin>;

// Breathing configuration constants
const BREATH_PERIOD_MS: u32 = 4000; // 4 seconds total cycle
const UPDATE_FREQUENCY_HZ: u32 = 100; // Updates per second
const UPDATE_DELAY_MS: u32 = 1000 / UPDATE_FREQUENCY_HZ;

// TODO: Create pre-computed sine table for smooth breathing effect
// The table should have 100 values representing one complete sine wave
// Values should be normalized to 0-100 (percentage of max brightness)
static SINE_TABLE: [u16; 100] = {
    let mut table = [0u16; 100];
    let mut i = 0;
    while i < 100 {
        // TODO: Calculate sine value for this position
        // 1. Calculate angle from position (0 to 2π)
        // 2. Calculate sine of angle
        // 3. Normalize from (-1,1) range to (0,1) range
        // 4. Convert to percentage (0-100)
        // let angle = ???;
        // let sine_value = ???;
        // table[i] = ???;
        i += 1;
    }
    table
};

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
    //     .freeze();
    
    // TODO: Configure GPIO for PWM output (PB6 = TIM4_CH1)
    // let gpiob = dp.???.split();
    // let pwm_pin = gpiob.pb6.into_alternate_push_pull();
    
    // TODO: Create delay for timing control
    // let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    // TODO: Configure Timer4 for PWM generation
    // Target 1kHz frequency for smooth LED control
    // let timer = Timer::new(dp.TIM4, &clocks);
    // let mut pwm = timer.???(pwm_pin, &mut Some(1.kHz()));
    
    // TODO: Enable PWM output
    // pwm.???();
    
    // TODO: Get maximum duty cycle value for calculations
    // let max_duty = pwm.???();
    
    // Initialize breathing phase
    let mut phase = 0u8;
    
    loop {
        // TODO: Get breathing value from pre-computed table
        // let breathing_percent = SINE_TABLE[phase as usize];
        
        // TODO: Convert percentage to PWM duty cycle
        // let duty_cycle = (max_duty * breathing_percent as u16) / 100;
        // pwm.set_duty_cycle(duty_cycle);
        
        // TODO: Update phase for next iteration
        // phase = (phase + 1) % 100;
        
        // TODO: Delay to maintain update frequency
        // delay.delay_ms(UPDATE_DELAY_MS as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sine_table() {
        // Verify sine table has correct properties
        assert_eq!(SINE_TABLE.len(), 100);
        
        // Check that table starts low and ends high
        assert!(SINE_TABLE[0] <= 10); // Should start near 0%
        assert!(SINE_TABLE[25] >= 40 && SINE_TABLE[25] <= 60); // Around 50%
        assert!(SINE_TABLE[50] >= 90); // Should be near 100%
    }
}