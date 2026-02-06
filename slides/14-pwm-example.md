# 🌊 PWM Example - Variable Brightness Control

---

## PWM Fundamentals

### 🎯 What is PWM?

PWM (Pulse Width Modulation) controls **power delivery** by rapidly switching a signal on and off with varying duty cycles.

```mermaid
graph TD
    subgraph "PWM Signal Characteristics"
        A[Period] --> B[Duty Cycle]
        B --> C[Frequency]
        C --> D[Amplitude]
    end
    
    subgraph "Control Parameters"
        E[ON Time] --> F[OFF Time]
        F --> G[Total Period]
        G --> H[Duty Cycle %]
    end
    
    B --> E
    
    style A fill:#FFB6C1
    style B fill:#98FB98
    style C fill:#4ECDC4
```

### 📊 PWM Duty Cycle Examples

```mermaid
gantt
    title PWM Duty Cycle Visualization
    dateFormat X
    axisFormat %dms
    
    section 25% Duty Cycle
    Signal HIGH  :0, 250
    Signal LOW   :250, 1000
    
    section 50% Duty Cycle  
    Signal HIGH  :0, 500
    Signal LOW   :500, 1000
    
    section 75% Duty Cycle
    Signal HIGH  :0, 750
    Signal LOW   :750, 1000
```

### 🌈 Why Use PWM for LED Brightness?

```mermaid
graph LR
    subgraph s1 ["Traditional Dimming"]
        A[Constant Power] --> B[Variable Resistor]
        B --> C[Wasted Power Heat]
        C --> D[Inefficient]
    end
    
    subgraph s2 ["PWM Dimming"]
        E[Digital Control] --> F[High-Speed Switching]
        F --> G[Average Power Control]
        G --> H[Efficient]
    end
    s1 ~~~ s2
    style F fill:#98FB98
    style G fill:#98FB98
    style H fill:#98FB98
```

### 🎯 Benefits of PWM

✅ **Efficient**: Minimal power wasted as heat  
✅ **Precise**: Fine-grained brightness control  
✅ **Digital**: Easy to implement in firmware  
✅ **Versatile**: Works for LEDs, motors, heaters  
✅ **Fast**: Invisible flicker at sufficient frequency  

---

## STM32F407 PWM Hardware

### 🎯 Timer PWM Capabilities

```mermaid
graph TD
    subgraph "STM32F407 Timers"
        A[TIM1 Advanced] --> B[PWM + Break/Dead-time]
        C[TIM2 General] --> D[PWM Generation]
        E[TIM3 General] --> F[PWM Generation]
        G[TIM4 General] --> H[PWM Generation]
        I[TIM5 General] --> J[PWM Generation]
        K[TIM9-14 General] --> L[Limited PWM]
    end
    
    subgraph "PWM Features"
        M[Multiple Channels] --> N[Up to 4 independent PWM]
        O[16-bit Resolution] --> P[65,536 duty levels]
        Q[Auto-reload] --> R[Continuous operation]
        S[Complementary outputs] --> T[Advanced motor control]
    end
    
    D --> M
    F --> M
    H --> M
    J --> M
    
    style M fill:#98FB98
    style P fill:#FF6B6B
```

### 📝 Timer PWM Block Diagram

```mermaid
graph LR
    subgraph "Timer PWM Module"
        A[Clock Input] --> B[Prescaler]
        B --> C[Counter]
        C --> D[Auto-Reload Register]
        D --> E[Compare Registers]
        E --> F[PWM Logic]
        F --> G[GPIO Outputs]
    end
    
    subgraph "Control Values"
        H[PSC - Prescaler] --> B
        I[ARR - Period] --> D
        J[CCRx - Duty] --> E
    end
    
    style A fill:#FFB6C1
    style G fill:#98FB98
```

### 🎛️ PWM Configuration Parameters

| **Parameter** | **Register** | **Purpose** | **Typical Value** |
|---------------|-------------|-------------|------------------|
| **Prescaler** | PSC | Divides input clock | 84 (for 1MHz) |
| **Period** | ARR | Determines PWM frequency | 1000 (1kHz) |
| **Duty Cycle** | CCR | Sets output high time | 0-1000 |
| **Polarity** | CCER | Active high/low | Active high |

### 📊 STM32F407 Timer Allocation

| **Timer** | **Type** | **PWM Channels** | **GPIO Pins** | **Use Case** |
|-----------|----------|------------------|---------------|--------------|
| **TIM1** | Advanced | 4 | PA8-PA10 | Advanced PWM |
| **TIM2** | General | 4 | PA0-PA3 | LED Control |
| **TIM3** | General | 4 | PA6-PA7, PB0-1 | Motor Control |
| **TIM4** | General | 4 | PB6-PB9 | LED PWM |
| **TIM5** | General | 4 | PA0-PA3 | General PWM |

---

## PWM Implementation with HAL

### 🎯 PWM Setup Steps

```mermaid
graph TD
    A[Enable Clock] --> B[Configure Timer]
    B --> C[Set PWM Mode]
    C --> D[Configure Frequency]
    D --> E[Set Initial Duty]
    E --> F[Enable Output]
    F --> G[Start Timer]
    
    style A fill:#FF6B6B
    style G fill:#98FB98
```

### 📝 PWM Configuration Code

```rust
use stm32f4xx_hal::{
    gpio::{gpiob::PB6, Alternate, PushPull},
    pwm::{Pins, Pwm, C1},
    prelude::*,
    stm32,
    timer::Timer,
};

// Type aliases for clarity
type LedPwmPin = PB6<Alternate<PushPull, 2>>; // TIM4_CH1 on PB6
type LedPwmChannel = Pwm<Timer4, C1, LedPwmPin>;

fn configure_pwm() -> LedPwmChannel {
    let dp = stm32::Peripherals::take().unwrap();
    
    // 1. Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .freeze();
    
    // 2. Configure GPIO for PWM output
    let gpiob = dp.GPIOB.split();
    let pwm_pin = gpiob.pb6.into_alternate_push_pull();
    
    // 3. Configure timer for PWM
    let timer = Timer::new(dp.TIM4, &clocks);
    
    // 4. Set PWM parameters: 1kHz frequency, 16-bit resolution
    let mut pwm = timer.pwm(
        pwm_pin,
        // 1kHz frequency at 84MHz APB1 clock
        &mut Some(1.kHz()),
    );
    
    pwm.enable();
    pwm
}
```

### 🔍 Understanding PWM Parameters

```rust
// Frequency calculation for 1kHz PWM:
// System Clock: 168MHz
// APB1 Timer Clock: 84MHz (after prescaler)
// Desired Frequency: 1kHz
// Calculation: 84,000,000 / 1,000 = 84,000 counter value

// Duty cycle range: 0 (off) to period value (full brightness)
// At 1kHz: 0 to 83,999
// Simplified: 0 to 1000 (scaled)

pwm.set_duty_cycle(pwm.get_max_duty() / 2); // 50% brightness
```

### 📚 PWM Control Methods

```rust
// Set brightness percentage
fn set_brightness(pwm: &mut LedPwmChannel, percentage: u8) {
    let max = pwm.get_max_duty();
    let duty = (max * percentage as u16) / 100;
    pwm.set_duty_cycle(duty);
}

// Fade in effect
fn fade_in(pwm: &mut LedPwmChannel) {
    for i in 0..=100 {
        set_brightness(pwm, i);
        delay.delay_ms(10u16);
    }
}

// Fade out effect
fn fade_out(pwm: &mut LedPwmChannel) {
    for i in (0..=100).rev() {
        set_brightness(pwm, i);
        delay.delay_ms(10u16);
    }
}
```

---

## Complete PWM Example

### 🎯 Full PWM LED Control Application

```rust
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

// Type aliases for clarity
type LedPwmPin = PB6<Alternate<PushPull, 2>>; // TIM4_CH1
type LedPwmChannel = Pwm<Timer4, C1, LedPwmPin>;

#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .freeze();
    
    // Configure GPIO for PWM output (PB6 = TIM4_CH1)
    let gpiob = dp.GPIOB.split();
    let pwm_pin = gpiob.pb6.into_alternate_push_pull();
    
    // Create delay for timing control
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    // Configure timer for PWM - 1kHz frequency
    let timer = Timer::new(dp.TIM4, &clocks);
    let mut pwm = timer.pwm(pwm_pin, &mut Some(1.kHz()));
    
    // Enable PWM output
    pwm.enable();
    
    // Get maximum duty cycle value
    let max_duty = pwm.get_max_duty();
    
    loop {
        // Fade in from 0% to 100%
        for duty in 0..=max_duty {
            pwm.set_duty_cycle(duty);
            delay.delay_ms(1u16);
        }
        
        // Fade out from 100% to 0%
        for duty in (0..=max_duty).rev() {
            pwm.set_duty_cycle(duty);
            delay.delay_ms(1u16);
        }
        
        // Hold at 50% brightness
        pwm.set_duty_cycle(max_duty / 2);
        delay.delay_ms(1000u16);
    }
}
```

### 🎯 Alternative: Direct Duty Cycle Control

```rust
#[entry]
fn main() -> ! {
    // ... setup code same as above ...
    
    // Pre-defined brightness levels
    let brightness_levels = [
        max_duty * 0,    // 0% - Off
        max_duty * 25,   // 25% - Dim
        max_duty * 50,   // 50% - Medium
        max_duty * 75,   // 75% - Bright
        max_duty * 100,  // 100% - Full
    ];
    
    loop {
        // Cycle through brightness levels
        for level in brightness_levels.iter() {
            pwm.set_duty_cycle(*level);
            delay.delay_ms(500u16);
        }
    }
}
```

### 📊 PWM Performance Characteristics

| **Brightness Level** | **Duty Cycle** | **Power Consumption** | **Perceived Brightness** |
|---------------------|-----------------|------------------------|--------------------------|
| **0%** | 0 | 0% | Dark |
| **25%** | 250/1000 | 25% | Dim |
| **50%** | 500/1000 | 50% | Medium |
| **75%** | 750/1000 | 75% | Bright |
| **100%** | 1000/1000 | 100% | Full |

### 🎉 Results

When you flash this code:
- LED will gradually fade from dark to full brightness
- Then fade back down
- Hold at 50% brightness
- Repeat the cycle continuously
- Smooth, flicker-free dimming effect

---

## 🎯 Exercise: PWM LED Control

**Navigate to:** 📁 [exercises/03-pwm-led](../../exercises/03-pwm-led/)

### ✅ Tasks:
1. Complete TODO sections in `src/main.rs`
2. Configure Timer4 for PWM generation
3. Set up GPIO pin PB6 for PWM output
4. Implement brightness control
5. Create breathing/fading effect
6. Test with `cargo check` and `cargo build`

### 🎉 Expected Result:
A smooth LED brightness control using PWM!

---

> **🎓 Next**: Reading accelerometer data via SPI interface