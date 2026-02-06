# 📐 Project 2: Digital Leveler

---

## Project Overview

### 🎯 Digital Leveler Project

Create a **digital leveler** that uses the accelerometer to detect board tilt and displays the level using the 4 LEDs on the STM32F407-Discovery board.

```mermaid
graph TD
    subgraph "Level Display Logic"
        A[Accelerometer Data] --> B[Tilt Calculation]
        B --> C[Direction Mapping]
        C --> D[LED Indication]
    end
    
    subgraph "LED Layout"
        E[North LED] --> F[Forward Tilt]
        G[East LED] --> H[Right Tilt]
        I[South LED] --> J[Backward Tilt]
        K[West LED] --> L[Left Tilt]
    end
    
    D --> E
    D --> G
    D --> I
    D --> K
    
    style D fill:#4ECDC4
    style B fill:#FFD93D
```

### 🎛️ Leveler Behavior

| **Tilt Direction** | **LED Active** | **Intensity** | **Threshold** |
|-------------------|----------------|---------------|--------------|
| **Level** | None | - | < 10° |
| **Forward** | North LED | Proportional | > 10° |
| **Backward** | South LED | Proportional | > 10° |
| **Right** | East LED | Proportional | > 10° |
| **Left** | West LED | Proportional | > 10° |
| **Diagonal** | Multiple LEDs | Combined | > 15° |

### 📊 Tilt Detection Algorithm

```mermaid
graph LR
    subgraph "Data Processing"
        A[Raw Accel] --> B[Low-pass Filter]
        B --> C[Tilt Angle Calc]
        C --> D[Direction Detect]
    end
    
    subgraph "Output Control"
        D --> E[LED Selection]
        E --> F[PWM Brightness]
        F --> G[Visual Feedback]
    end
    
    style C fill:#98FB98
    style F fill:#FF6B6B
```

---

## Tilt Calculation Mathematics

### 🎯 Acceleration to Tilt Angle

Convert accelerometer readings to tilt angles using **trigonometry**:

```rust
// Calculate tilt angles from accelerometer data
fn calculate_tilt_angles(accel: &AccelerometerData) -> TiltAngles {
    let pitch = accel.y.atan2(accel.z).to_degrees(); // Forward/backward tilt
    let roll = accel.x.atan2(accel.z).to_degrees();  // Left/right tilt
    
    TiltAngles { pitch, roll }
}
```

### 📐 Trigonometric Relationships

```mermaid
graph TD
    subgraph "Tilt Components"
        A[X-Axis] --> B[Roll Angle]
        C[Y-Axis] --> D[Pitch Angle]
        E[Z-Axis] --> F[Gravity Reference]
    end
    
    subgraph "Angle Calculation"
        B --> G["atan2(X, Z)"]
        D --> H["atan2(Y, Z)"]
        F --> G
        F --> H
    end
    
    style G fill:#4ECDC4
    style H fill:#FFD93D
```

### 📊 Tilt Angle Ranges

| **Angle Range** | **Interpretation** | **LED Response** |
|----------------|-------------------|------------------|
| **-5° to +5°** | Level | No LEDs |
| **+5° to +15°** | Slight tilt | Dim LED (25%) |
| **+15° to +30°** | Moderate tilt | Medium LED (50%) |
| **+30° to +45°** | Strong tilt | Bright LED (75%) |
| **> +45°** | Extreme tilt | Full LED (100%) |

### 🔍 Implementation Details

```rust
struct TiltAngles {
    pitch: f32, // Forward (+) / Backward (-) in degrees
    roll: f32,  // Right (+) / Left (-) in degrees
}

struct LevelerConfig {
    threshold_deg: f32,    // Minimum angle to activate LED
    max_angle_deg: f32,    // Angle for full LED brightness
    dead_zone_deg: f32,   // Angle range considered "level"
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
```

---

## LED Mapping and Control

### 🎯 Direction Mapping Logic

```mermaid
graph TD
    subgraph "Tilt Direction Detection"
        A[Abs(Roll) > Threshold] --> B[Roll > 0?]
        B -->|Yes| C[East LED]
        B -->|No| D[West LED]
        
        E[Abs(Pitch) > Threshold] --> F[Pitch > 0?]
        F -->|Yes| G[North LED]
        F -->|No| H[South LED]
    end
    
    subgraph "LED Intensity Calculation"
        I[Angle Magnitude] --> J[Normalize to 0-1]
        J --> K[Map to PWM Duty]
        K --> L[Set LED Brightness]
    end
    
    C --> I
    D --> I
    G --> I
    H --> I
    
    style J fill:#98FB98
    style K fill:#FF6B6B
```

### 📝 LED Control Implementation

```rust
struct LevelerLeds {
    north: LedPwmChannel, // PD12 - Forward tilt
    east: LedPwmChannel,  // PD13 - Right tilt
    south: LedPwmChannel, // PD14 - Backward tilt
    west: LedPwmChannel,  // PD15 - Left tilt
    config: LevelerConfig,
}

impl LevelerLeds {
    fn update_from_tilt(&mut self, tilt: &TiltAngles) {
        // Clear all LEDs first
        self.all_off();
        
        // Calculate LED intensities from tilt angles
        let north_intensity = self.calculate_intensity(tilt.pitch);
        let south_intensity = self.calculate_intensity(-tilt.pitch);
        let east_intensity = self.calculate_intensity(tilt.roll);
        let west_intensity = self.calculate_intensity(-tilt.roll);
        
        // Set LED brightness based on tilt
        self.set_led_brightness("north", north_intensity);
        self.set_led_brightness("south", south_intensity);
        self.set_led_brightness("east", east_intensity);
        self.set_led_brightness("west", west_intensity);
    }
    
    fn calculate_intensity(&self, angle: f32) -> f32 {
        if angle.abs() < self.config.dead_zone_deg {
            0.0 // Inside dead zone, no LED
        } else if angle.abs() < self.config.threshold_deg {
            0.0 // Below threshold, no LED
        } else if angle.abs() >= self.config.max_angle_deg {
            1.0 // Maximum angle, full brightness
        } else {
            // Linear mapping between threshold and max angle
            let normalized = (angle.abs() - self.config.threshold_deg) 
                / (self.config.max_angle_deg - self.config.threshold_deg);
            normalized.clamp(0.0, 1.0)
        }
    }
}
```

### 🎛️ PWM Intensity Control

```rust
impl LevelerLeds {
    fn set_led_brightness(&mut self, direction: &str, intensity: f32) {
        let max_duty = self.north.get_max_duty();
        let duty_cycle = (max_duty as f32 * intensity) as u16;
        
        match direction {
            "north" => self.north.set_duty_cycle(duty_cycle),
            "south" => self.south.set_duty_cycle(duty_cycle),
            "east" => self.east.set_duty_cycle(duty_cycle),
            "west" => self.west.set_duty_cycle(duty_cycle),
            _ => {}
        }
    }
    
    fn all_off(&mut self) {
        let zero = 0;
        self.north.set_duty_cycle(zero);
        self.south.set_duty_cycle(zero);
        self.east.set_duty_cycle(zero);
        self.west.set_duty_cycle(zero);
    }
}
```

---

## Filtering and Stability

### 🎯 Noise Filtering

Accelerometer data contains **noise and vibrations** that need filtering for stable leveler operation.

```mermaid
graph TD
    subgraph "Filtering Stages"
        A[Raw Accelerometer] --> B[Low-pass Filter]
        B --> C[Moving Average]
        C --> D[Threshold Detection]
        D --> E[LED Control]
    end
    
    subgraph "Filter Benefits"
        F[Noise Reduction] --> G[Stable Display]
        H[Prevent LED Flicker] --> I[Smooth Transitions]
        J[Ignore Small Vibrations] --> K[Reliable Leveling]
    end
    
    B --> F
    C --> H
    D --> J
    
    style B fill:#4ECDC4
    style C fill:#FFD93D
    style D fill:#98FB98
```

### 📚 Moving Average Filter

```rust
struct MovingAverageFilter {
    buffer: [AccelerometerData; 8],
    index: usize,
    initialized: bool,
}

impl MovingAverageFilter {
    fn new() -> Self {
        Self {
            buffer: [AccelerometerData { x: 0.0, y: 0.0, z: 0.0 }; 8],
            index: 0,
            initialized: false,
        }
    }
    
    fn update(&mut self, new_data: AccelerometerData) -> AccelerometerData {
        self.buffer[self.index] = new_data;
        self.index = (self.index + 1) % self.buffer.len();
        
        if !self.initialized && self.index == 0 {
            self.initialized = true;
        }
        
        // Calculate average
        let mut sum = AccelerometerData { x: 0.0, y: 0.0, z: 0.0 };
        let count = if self.initialized { 
            self.buffer.len() 
        } else { 
            self.index 
        };
        
        for i in 0..count {
            sum.x += self.buffer[i].x;
            sum.y += self.buffer[i].y;
            sum.z += self.buffer[i].z;
        }
        
        AccelerometerData {
            x: sum.x / count as f32,
            y: sum.y / count as f32,
            z: sum.z / count as f32,
        }
    }
}
```

### 🔍 Hysteresis for Stability

```rust
struct HysteresisFilter {
    previous_state: String,
    last_change_time: u32,
    min_stable_time: u32,
}

impl HysteresisFilter {
    fn new() -> Self {
        Self {
            previous_state: "level".to_string(),
            last_change_time: 0,
            min_stable_time: 1000, // 1 second stability required
        }
    }
    
    fn update(&mut self, new_state: &str, current_time: u32) -> &str {
        if new_state != self.previous_state {
            if current_time - self.last_change_time >= self.min_stable_time {
                self.previous_state = new_state.to_string();
                self.last_change_time = current_time;
            }
        } else {
            self.last_change_time = current_time;
        }
        
        &self.previous_state
    }
}
```

---

## Complete Leveler Implementation

### 🎯 Full Project Structure

```mermaid
graph TD
    subgraph "Hardware Setup"
        A[Configure Accelerometer] --> B[Configure PWM LEDs]
        B --> C[Initialize Filters]
    end
    
    subgraph "Main Loop"
        D[Read Accelerometer] --> E[Apply Filters]
        E --> F[Calculate Tilt]
        F --> G[Update LEDs]
        G --> H[Delay]
        H --> D
    end
    
    A --> D
    
    style A fill:#FF6B6B
    style G fill:#98FB98
```

### 📝 Complete Leveler Implementation

```rust
#![no_std]
#![no_main]

use panic_halt as _;

use stm32f4xx_hal::{
    gpio::{gpiod::{PD12, PD13, PD14, PD15}, Alternate, PushPull},
    pwm::{Pins, Pwm, C1, C2, C3, C4},
    prelude::*,
    spi::{Spi, Mode, Phase, Polarity},
    stm32,
    timer::{Timer, Delay},
    gpio::{gpioa::{PA4, PA5, PA6, PA7}, Input, Output},
    hal::{blocking::spi::Transfer, digital::v2::OutputPin},
};

use cortex_m_rt::entry;
use nb::block;

// Type aliases
type LedPins = (
    PD12<Alternate<PushPull, 2>>, // TIM4_CH1
    PD13<Alternate<PushPull, 2>>, // TIM4_CH2
    PD14<Alternate<PushPull, 2>>, // TIM4_CH3
    PD15<Alternate<PushPull, 2>>, // TIM4_CH4
);

type LevelerPwm = Pwm<Timer4, (C1, C2, C3, C4), LedPins>;

struct AccelerometerData {
    x: f32, y: f32, z: f32,
}

struct TiltAngles {
    pitch: f32, roll: f32,
}

#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .pclk2(84.MHz())
        .freeze();
    
    // Configure LEDs
    let gpiod = dp.GPIOD.split();
    let led_pins = (
        gpiod.pd12.into_alternate_push_pull(),
        gpiod.pd13.into_alternate_push_pull(),
        gpiod.pd14.into_alternate_push_pull(),
        gpiod.pd15.into_alternate_push_pull(),
    );
    
    let timer = Timer::new(dp.TIM4, &clocks);
    let mut leds = timer.pwm(led_pins, &mut Some(1.kHz()));
    leds.enable();
    
    // Configure accelerometer (using previous exercise code)
    // ... accelerometer setup code ...
    
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    loop {
        // Read accelerometer data
        // let accel_data = read_acceleration();
        
        // Calculate tilt angles
        // let tilt = calculate_tilt_angles(&accel_data);
        
        // Update LED display based on tilt
        // update_leds_from_tilt(&mut leds, &tilt);
        
        delay.delay_ms(50u16); // 20Hz update rate
    }
}

fn calculate_tilt_angles(accel: &AccelerometerData) -> TiltAngles {
    // Calculate pitch and roll from accelerometer data
    use core::f32::consts::PI;
    
    let pitch = (accel.y.atan2(accel.z) * 180.0 / PI); // Forward/backward
    let roll = (accel.x.atan2(accel.z) * 180.0 / PI);  // Left/right
    
    TiltAngles { pitch, roll }
}
```

---

## Testing and Calibration

### 🎯 Calibration Procedure

```mermaid
graph TD
    subgraph "Calibration Steps"
        A[Place Board Level] --> B[Measure Gravity Offset]
        B --> C[Store Reference Values]
        C --> D[Test Tilt Response]
        D --> E[Verify LED Mapping]
        E --> F[Adjust Thresholds]
    end
    
    subgraph "Verification Tests"
        G[Tilt Forward] --> H[North LED Brightens]
        I[Tilt Backward] --> J[South LED Brightens]
        K[Tilt Right] --> L[East LED Brightens]
        M[Tilt Left] --> N[West LED Brightens]
    end
    
    D --> G
    D --> I
    D --> K
    D --> M
    
    style B fill:#4ECDC4
    style H fill:#98FB98
```

### 📊 Leveler Test Cases

| **Test Condition** | **Expected LED Response** | **Verification** |
|-------------------|---------------------------|-----------------|
| **Board Level** | All LEDs off | ✅ No visual indication |
| **Forward 15°** | North LED dim | ✅ Correct direction |
| **Forward 45°** | North LED bright | ✅ Intensity proportional |
| **Backward 30°** | South LED medium | ✅ Opposite direction |
| **Right 20°** | East LED dim | ✅ Lateral detection |
| **Left 50°** | West LED bright | ✅ Full response |

### 🔍 Troubleshooting Guide

```mermaid
graph TD
    subgraph "Common Issues"
        A[LEDs Always On] --> B[Check Threshold Settings]
        C[LEDs Never On] --> D[Verify Accelerometer Data]
        E[Wrong LED Direction] --> F[Check Axis Mapping]
        G[LED Flickering] --> H[Increase Filter Length]
    end
    
    subgraph "Solutions"
        B --> I[Adjust threshold_deg in config]
        D --> J[Verify SPI communication]
        F --> K[Check pitch/roll assignments]
        H --> L[Increase moving average window]
    end
    
    A --> I
    C --> J
    E --> K
    G --> L
    
    style I fill:#FF6B6B
    style J fill:#4ECDC4
    style K fill:#FFD93D
    style L fill:#98FB98
```

### 🎯 Performance Optimization

```rust
// Optimized update loop with timing control
fn optimized_leveler_loop() -> ! {
    let mut last_update = 0;
    const UPDATE_INTERVAL_MS: u32 = 50; // 20Hz
    
    loop {
        let current_time = get_system_time(); // Implement timer-based time
        
        if current_time - last_update >= UPDATE_INTERVAL_MS {
            // Read and process accelerometer
            let accel_data = read_acceleration();
            let filtered_data = moving_average_filter.update(accel_data);
            let tilt = calculate_tilt_angles(&filtered_data);
            update_led_display(&mut leds, &tilt);
            
            last_update = current_time;
        }
        
        // Enter low-power mode during idle
        cortex_m::asm::wfi();
    }
}
```

### 🎉 Success Criteria

When this project runs:
- LEDs correctly indicate tilt direction
- LED brightness proportional to tilt angle
- Smooth transitions without flickering
- Stable reading at rest (all LEDs off)
- Accurate direction detection for all four directions
- Responsive but not jittery feedback

---

## 🎯 Exercise: Digital Leveler Project


### ✅ Tasks:
1. Complete TODO sections in `src/main.rs`
2. Configure all 4 PWM channels for LEDs
3. Implement tilt angle calculation
4. Create LED mapping logic
5. Add filtering for stability
6. Test with `cargo check` and `cargo build`

### 🎉 Expected Result:
A working digital leveler that shows tilt direction and magnitude using the 4 LEDs!

---
