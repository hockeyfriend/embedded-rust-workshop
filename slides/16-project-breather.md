# 🫁 Project 1: Breathing LED

---

## Project Overview

### 🎯 Breathing LED Project

Create a **smooth, organic breathing effect** using PWM to gradually fade an LED in and out, simulating natural respiration.

```mermaid
graph TD
    subgraph "Breathing Pattern"
        A[Dark] --> B[Gradual Brightening]
        B --> C[Peak Brightness]
        C --> D[Gradual Dimming]
        D --> E[Dark]
        E --> A
    end
    
    subgraph "Technical Implementation"
        F[PWM Control] --> G[Sine Wave Pattern]
        G --> H[Smooth Transitions]
        H --> I[Variable Speed]
    end
    
    A --> F
    
    style C fill:#FFD93D
    style G fill:#98FB98
```

### 🌊 Breathing Effect Characteristics

| **Phase** | **Duration** | **Duty Cycle** | **Visual Effect** |
|-----------|--------------|----------------|-------------------|
| **Inhale** | 2 seconds | 0% → 100% | Gradual brightening |
| **Hold** | 0.5 seconds | 100% | Peak brightness |
| **Exhale** | 2 seconds | 100% → 0% | Gradual dimming |
| **Rest** | 0.5 seconds | 0% | Dark rest |

### 🎛️ Control Requirements

```mermaid
graph LR
    subgraph "Input Parameters"
        A[Breath Rate] --> B[Inhale Duration]
        C[Peak Brightness] --> D[Maximum PWM]
        E[Smoothness] --> F[Update Frequency]
    end
    
    subgraph "Output Control"
        G[PWM Duty Cycle] --> H[LED Brightness]
        I[Timing Control] --> J[Phase Transitions]
    end
    
    B --> G
    D --> G
    F --> I
    
    style G fill:#4ECDC4
    style H fill:#45B7D1
```

---

##  Sine Wave Generation

### 🎯 Mathematical Background

The breathing effect follows a **sine wave pattern** for natural, smooth transitions:

```rust
// Sine wave formula for breathing effect
// brightness = (sin(phase) + 1) * 0.5 * max_brightness
// where phase goes from 0 to 2π for one complete cycle
```

### 📊 Sine Wave Generation Methods

```mermaid
graph TD
    subgraph "Method 1: Pre-computed Table"
        A[256 Values] --> B[Fast Lookup]
        B --> C[Memory Efficient]
        C --> D[Fixed Resolution]
    end
    
    subgraph "Method 2: Real-time Calculation"
        E[Mathematical Functions] --> F[High Precision]
        F --> G[CPU Intensive]
        G --> H[Flexible Parameters]
    end
    
    subgraph "Method 3: Polynomial Approximation"
        I[Chebyshev] --> J[Good Balance]
        J --> K[Memory Efficient]
        K --> L[Reasonable Speed]
    end
    
    style B fill:#FF6B6B
    style F fill:#4ECDC4
    style J fill:#96CEB4
```

### 📝 Pre-computed Sine Table Implementation

```rust
// Pre-computed sine table for breathing effect
static SINE_TABLE: [u16; 256] = {
    let mut table = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let angle = (i as f32 / 256.0) * 2.0 * core::f32::consts::PI;
        let sine_value = (angle.sin() + 1.0) * 0.5; // Normalize to 0-1
        table[i] = (sine_value * 65535.0) as u16; // Convert to u16
        i += 1;
    }
    table
};

fn get_breathing_value(phase: u8) -> u16 {
    SINE_TABLE[phase as usize]
}
```

### 🎛️ Alternative: Real-time Calculation

```rust
use core::f32::consts::PI;

fn calculate_breathing_value(time: f32, period: f32) -> f32 {
    let phase = (time / period) * 2.0 * PI;
    (phase.sin() + 1.0) * 0.5 // Normalize to 0-1
}

fn breathing_pwm_value(time: f32, period: f32, max_duty: u16) -> u16 {
    let normalized = calculate_breathing_value(time, period);
    (normalized * max_duty as f32) as u16
}
```

---

## Complete Breather Implementation

### 🎯 Full Project Structure

```mermaid
graph TD
    subgraph "Initialization"
        A[Configure PWM] --> B[Set Frequency]
        B --> C[Create Sine Table]
        C --> D[Initialize Timer]
    end
    
    subgraph "Main Loop"
        E[Update Phase] --> F[Calculate Duty]
        F --> G[Set PWM Value]
        G --> H[Delay Update]
        H --> E
    end
    
    A --> E
    
    style A fill:#FF6B6B
    style G fill:#98FB98
```

### 📝 Complete Breather Implementation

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

// Type aliases
type LedPwmPin = PB6<Alternate<PushPull, 2>>;
type LedPwmChannel = Pwm<Timer4, C1, LedPwmPin>;

// Breathing configuration
const BREATH_PERIOD_MS: u32 = 4000; // 4 seconds total (2 in, 2 out)
const UPDATE_FREQUENCY_HZ: u32 = 100; // Update 100 times per second
const UPDATE_DELAY_MS: u32 = 1000 / UPDATE_FREQUENCY_HZ; // 10ms updates

// Pre-computed sine table for smooth breathing
static SINE_TABLE: [u16; 100] = {
    let mut table = [0u16; 100];
    let mut i = 0;
    while i < 100 {
        let angle = (i as f32 / 100.0) * 2.0 * core::f32::consts::PI;
        let sine_value = (angle.sin() + 1.0) * 0.5; // Normalize to 0-1
        table[i] = (sine_value * 100.0) as u16; // Convert to 0-100 percentage
        i += 1;
    }
    table
};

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
    
    // Configure GPIO for PWM (PB6 = TIM4_CH1)
    let gpiob = dp.GPIOB.split();
    let pwm_pin = gpiob.pb6.into_alternate_push_pull();
    
    // Create delay for timing control
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    // Configure PWM - 1kHz frequency
    let timer = Timer::new(dp.TIM4, &clocks);
    let mut pwm = timer.pwm(pwm_pin, &mut Some(1.kHz()));
    pwm.enable();
    
    let max_duty = pwm.get_max_duty();
    let mut phase = 0u8;
    
    loop {
        // Get breathing value from pre-computed table
        let breathing_percent = SINE_TABLE[phase as usize];
        
        // Convert percentage to PWM duty cycle
        let duty_cycle = (max_duty * breathing_percent as u16) / 100;
        pwm.set_duty_cycle(duty_cycle);
        
        // Update phase for next iteration
        phase = (phase + 1) % 100;
        
        // Delay to maintain update frequency
        delay.delay_ms(UPDATE_DELAY_MS as u16);
    }
}
```

### 🔍 Breathing Pattern Customization

```rust
// Customizable breathing parameters
struct BreatherConfig {
    period_ms: u32,        // Total breathing cycle duration
    min_brightness: u8,    // Minimum brightness percentage (0-100)
    max_brightness: u8,    // Maximum brightness percentage (0-100)
    update_freq_hz: u32,   // Update frequency for smoothness
}

impl BreatherConfig {
    fn slow() -> Self {
        Self { 
            period_ms: 8000,   // 8 seconds
            min_brightness: 10, // Never completely off
            max_brightness: 100,
            update_freq_hz: 50,  // Slower updates
        }
    }
    
    fn fast() -> Self {
        Self {
            period_ms: 2000,    // 2 seconds
            min_brightness: 0,  // Completely off
            max_brightness: 80, // Slightly dimmer peak
            update_freq_hz: 200, // Very smooth
        }
    }
}
```

---

## Enhancements and Variations

### 🎯 Advanced Breathing Effects

```mermaid
graph TD
    subgraph "Breathing Variations"
        A[Linear Breathing] --> B[Sine Wave Breathing]
        B --> C[Exponential Breathing]
        C --> D[Custom Curves]
    end
    
    subgraph "Multi-LED Effects"
        E[Sequential Breathing] --> F[Opposite Phase]
        F --> G[Wave Patterns]
        G --> H[Random Variations]
    end
    
    B --> E
    
    style B fill:#FFD93D
    style G fill:#4ECDC4
```

### 📚 Multiple LED Breathing Patterns

```rust
// Multi-LED breathing with phase shifts
fn multi_led_breathing() -> ! {
    // Configure multiple PWM channels
    let mut leds = [
        (pwm_north, 0u8),   // Phase 0
        (pwm_east,  25u8),   // Phase 90°
        (pwm_south, 50u8),  // Phase 180°
        (pwm_west,  75u8),  // Phase 270°
    ];
    
    loop {
        for (pwm, phase) in leds.iter_mut() {
            let breathing_percent = SINE_TABLE[*phase as usize];
            let duty_cycle = (max_duty * breathing_percent as u16) / 100;
            pwm.set_duty_cycle(duty_cycle);
            *phase = (*phase + 1) % 100;
        }
        
        delay.delay_ms(UPDATE_DELAY_MS as u16);
    }
}
```

### 🎛️ Interactive Breathing Control

```rust
// Breath rate control with user input (if button available)
struct InteractiveBreather {
    base_period: u32,
    current_period: u32,
    max_period: u32,
    min_period: u32,
}

impl InteractiveBreather {
    fn new() -> Self {
        Self {
            base_period: 4000,
            current_period: 4000,
            max_period: 10000,  // 10 seconds
            min_period: 1000,   // 1 second
        }
    }
    
    fn adjust_rate(&mut self, faster: bool) {
        if faster && self.current_period > self.min_period {
            self.current_period = (self.current_period * 3) / 4; // 25% faster
        } else if !faster && self.current_period < self.max_period {
            self.current_period = (self.current_period * 5) / 4; // 25% slower
        }
    }
    
    fn get_update_delay(&self) -> u32 {
        self.current_period / 100 // Maintain 100 steps per cycle
    }
}
```

### 📊 Performance Considerations

| **Optimization** | **Benefit** | **Trade-off** |
|------------------|-------------|---------------|
| **Pre-computed Table** | Fast execution | Memory usage |
| **Lower Update Rate** | CPU savings | Less smooth |
| **Integer Math** | No float ops | Limited precision |
| **DMA PWM** | CPU free | Complexity |

### 🎉 Success Criteria

When this project runs:
- LED should smoothly fade in and out
- Pattern should repeat continuously
- No visible flicker or stuttering
- Breathing rate should be natural (~4 seconds total)
- Multiple LEDs should have coordinated patterns

---

## 🎯 Exercise: Breathing LED Project

**Navigate to:** 📁 [exercises/05-breather-project](../../exercises/05-breather-project/)

### ✅ Tasks:
1. Complete TODO sections in `src/main.rs`
2. Implement sine wave generation (table or calculation)
3. Create smooth PWM transitions
4. Add configurable breathing parameters
5. Test with `cargo check` and `cargo build`
6. Optional: Add multi-LED coordination

### 🎉 Expected Result:
A smooth, organic breathing LED effect that simulates natural respiration!

---

