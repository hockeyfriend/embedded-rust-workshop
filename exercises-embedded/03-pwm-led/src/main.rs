#![no_main]
#![no_std]

// Halt on panic
use panic_halt as _;

use cortex_m_rt::entry;
use stm32f4xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    if let Some(dp) = pac::Peripherals::take() {
        // Set up the system clock.
        let mut rcc = dp.RCC.constrain();

        let gpiod = dp.GPIOD.split(&mut rcc);
        //let led = gpiod.pd13.into_push_pull_output();
        let l1 = gpiod.pd13.into_alternate::<2>();
        let l2 = gpiod.pd12.into_alternate::<2>();

        let (_, (ch1, ch2, ..)) = dp.TIM4.pwm_us(100.micros(), &mut rcc);
        let mut ch1 = ch1.with(l2);
        let mut _ch2 = ch2.with(l1);

        let max_duty = ch1.get_max_duty();
        ch1.set_duty(max_duty / 2);
        ch1.enable();
        loop {
            for duty in 0..=max_duty {
                ch1.set_duty(duty);
                cortex_m::asm::delay(100_000);
            }
        }
    }

    loop {
        cortex_m::asm::nop();
    }
}
