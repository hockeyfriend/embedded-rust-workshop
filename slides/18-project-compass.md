# 🧭 Project 3: Accelerometer Compass

---

## Project Overview

### 🎯 Accelerometer Compass Project

Create a **digital compass** that uses the accelerometer's X/Y axes to determine direction when the board is tilted, displaying the direction using the 4 LEDs.

```mermaid
graph TD
    subgraph "Compass Logic"
        A[X/Y Acceleration] --> B[Direction Calculation]
        B --> C[Quadrant Detection]
        C --> D[LED Selection]
    end
    
    subgraph "LED Direction Mapping"
        E[North LED] --> F["Y > 0, |X| < |Y|"]
        G[East LED] --> H["X > 0, |X| > |Y|"]
        I[South LED] --> J["Y < 0, |X| < |Y|"]
        K[West LED] --> L["X < 0, |X| > |Y|"]
    end
    
    D --> E
    D --> G
    D --> I
    D --> K
    
    style D fill:#4ECDC4
    style B fill:#FFD93D
```

### 🧭 Compass Direction Behavior

| **Tilt Direction** | **Primary LED** | **Secondary LED** | **Pattern** |
|-------------------|-----------------|------------------|-------------|
| **North** | North LED | None | Single LED |
| **Northeast** | North LED | East LED | Both LEDs, similar intensity |
| **East** | East LED | None | Single LED |
| **Southeast** | South LED | East LED | Both LEDs, similar intensity |
| **South** | South LED | None | Single LED |
| **Southwest** | South LED | West LED | Both LEDs, similar intensity |
| **West** | West LED | None | Single LED |
| **Northwest** | North LED | West LED | Both LEDs, similar intensity |

### 📊 Compass Algorithm Flow

```mermaid
graph LR
    subgraph "Input Processing"
        A[Read X/Y Accel] --> B[Filter Data]
        B --> C[Normalize Values]
    end
    
    subgraph "Direction Calculation"
        C --> D[Calculate Angle]
        D --> E[Determine Quadrant]
        E --> F[Select LEDs]
    end
    
    subgraph "Output Control"
        F --> G[Calculate Intensities]
        G --> H[Set PWM Duty]
        H --> I[Visual Feedback]
    end
    
    style D fill:#98FB98
    style G fill:#FF6B6B
```

---

## Direction Calculation Mathematics

### 🎯 Accelerometer to Direction

When the board is **tilted on edge**, gravity provides a consistent reference for direction:

```rust
// Calculate compass direction from X/Y acceleration
fn calculate_direction(accel: &AccelerometerData) -> CompassDirection {
    // Only use X and Y when Z is negative (board tilted on edge)
    if accel.z > -0.5 {
        return CompassDirection::Flat; // Board is flat
    }
    
    // Calculate angle from X/Y axes
    let angle = accel.y.atan2(accel.x).to_degrees(); // 0° = East
    let magnitude = (accel.x * accel.x + accel.y * accel.y).sqrt();
    
    CompassDirection::from_angle_and_magnitude(angle, magnitude)
}
```

### 🧭 Angle to Direction Mapping

```mermaid
graph TD
    subgraph "Angle Ranges"
        A[-22.5° to 22.5°] --> B[East]
        C[22.5° to 67.5°] --> D[Northeast]
        E[67.5° to 112.5°] --> F[North]
        G[112.5° to 157.5°] --> H[Northwest]
        I[157.5° to -157.5°] --> J[West]
        K[-157.5° to -112.5°] --> L[Southwest]
        M[-112.5° to -67.5°] --> N[South]
        O[-67.5° to -22.5°] --> P[Southeast]
    end
    
    subgraph "LED Mapping"
        B --> Q[East LED]
        D --> R[North + East LEDs]
        F --> S[North LED]
        H --> T[North + West LEDs]
        J --> U[West LED]
        L --> V[South + West LEDs]
        N --> W[South LED]
        P --> X[South + East LEDs]
    end
    
    style Q fill:#FFD93D
    style S fill:#4ECDC4
    style U fill:#45B7D1
    style W fill:#96CEB4
```

### 📊 Direction Data Structure

```rust
#[derive(Debug, Clone, Copy)]
pub enum CompassDirection {
    Flat,                   // Board is flat, no direction
    East,                   // 0°
    Northeast,              // 45°
    North,                  // 90°
    Northwest,              // 135°
    West,                   // 180° / -180°
    Southwest,              // -135°
    South,                  // -90°
    Southeast,              // -45°
}

impl CompassDirection {
    fn from_angle_and_magnitude(angle: f32, magnitude: f32) -> Self {
        if magnitude < 0.3 {
            return Self::Flat; // Not enough tilt for reliable direction
        }
        
        // Normalize angle to 0-360 degrees
        let normalized = if angle < 0.0 { angle + 360.0 } else { angle };
        
        match normalized {
            0.0..=22.5 | 337.5..=360.0 => Self::East,
            22.5..=67.5 => Self::Northeast,
            67.5..=112.5 => Self::North,
            112.5..=157.5 => Self::Northwest,
            157.5..=202.5 => Self::West,
            202.5..=247.5 => Self::Southwest,
            247.5..=292.5 => Self::South,
            292.5..=337.5 => Self::Southeast,
            _ => Self::Flat,
        }
    }
}
```

---

## LED Intensity and Blending

### 🎯 Multi-LED Intensity Control

For diagonal directions, **blend multiple LEDs** to indicate intermediate directions:

```rust
struct CompassLeds {
    north: LedPwmChannel, // PD12
    east: LedPwmChannel,  // PD13
    south: LedPwmChannel, // PD14
    west: LedPwmChannel,  // PD15
    max_duty: u16,
}

impl CompassLeds {
    fn update_direction(&mut self, direction: CompassDirection) {
        // Clear all LEDs first
        self.all_off();
        
        match direction {
            CompassDirection::Flat => self.all_off(),
            CompassDirection::North => self.set_single_led("north", 1.0),
            CompassDirection::Northeast => self.set_diagonal_leds("north", "east", 0.8),
            CompassDirection::East => self.set_single_led("east", 1.0),
            CompassDirection::Southeast => self.set_diagonal_leds("south", "east", 0.8),
            CompassDirection::South => self.set_single_led("south", 1.0),
            CompassDirection::Southwest => self.set_diagonal_leds("south", "west", 0.8),
            CompassDirection::West => self.set_single_led("west", 1.0),
            CompassDirection::Northwest => self.set_diagonal_leds("north", "west", 0.8),
        }
    }
}
```

### 🌈 LED Blending Algorithm

```mermaid
graph TD
    subgraph "Single Direction"
        A[Primary LED] --> B[100% Intensity]
        B --> C[Other LEDs Off]
    end
    
    subgraph "Diagonal Direction"
        D[Two LEDs] --> E[80% Intensity Each]
        E --> F[Visual Blend Effect]
    end
    
    subgraph "Intensity Calculation"
        G[Direction Weight] --> H[LED Brightness]
        H --> I[PWM Duty Cycle]
    end
    
    C --> G
    F --> G
    
    style E fill:#FFD93D
    style H fill:#4ECDC4
```

### 📝 LED Intensity Implementation

```rust
impl CompassLeds {
    fn set_single_led(&mut self, direction: &str, intensity: f32) {
        let duty = (self.max_duty as f32 * intensity) as u16;
        
        match direction {
            "north" => self.north.set_duty_cycle(duty),
            "east" => self.east.set_duty_cycle(duty),
            "south" => self.south.set_duty_cycle(duty),
            "west" => self.west.set_duty_cycle(duty),
            _ => {}
        }
    }
    
    fn set_diagonal_leds(&mut self, led1: &str, led2: &str, intensity: f32) {
        // Set both LEDs with same intensity for diagonal indication
        self.set_single_led(led1, intensity);
        self.set_single_led(led2, intensity);
    }
    
    fn all_off(&mut self) {
        self.north.set_duty_cycle(0);
        self.east.set_duty_cycle(0);
        self.south.set_duty_cycle(0);
        self.west.set_duty_cycle(0);
    }
}
```

---

## Advanced Direction Features

### 🎯 Precision Direction Detection

Implement **sub-degree precision** for smooth direction transitions:

```rust
struct AdvancedCompass {
    last_direction: CompassDirection,
    direction_history: [CompassDirection; 8],
    history_index: usize,
    stability_threshold: u8,
}

impl AdvancedCompass {
    fn new() -> Self {
        Self {
            last_direction: CompassDirection::Flat,
            direction_history: [CompassDirection::Flat; 8],
            history_index: 0,
            stability_threshold: 6, // 6/8 same direction to update
        }
    }
    
    fn get_stable_direction(&mut self, new_direction: CompassDirection) -> CompassDirection {
        // Add to history
        self.direction_history[self.history_index] = new_direction;
        self.history_index = (self.history_index + 1) % self.direction_history.len();
        
        // Count most common direction
        let mut direction_counts = [0; 10];
        for dir in &self.direction_history {
            direction_counts[*dir as usize] += 1;
        }
        
        let max_count = *direction_counts.iter().max().unwrap();
        let most_common = direction_counts.iter()
            .position(|&count| count == max_count)
            .unwrap();
        
        let stable_direction = CompassDirection::from(most_common);
        
        // Only update if stable enough
        if max_count >= self.stability_threshold {
            self.last_direction = stable_direction;
        }
        
        self.last_direction
    }
}
```

### 🎛️ Smooth Direction Transitions

```mermaid
graph TD
    subgraph "Direction Filtering"
        A[Raw Direction] --> B[Stability Check]
        B --> C[History Analysis]
        C --> D[Confidence Calculation]
        D --> E[Direction Update]
    end
    
    subgraph "LED Control"
        E --> F[Smooth Intensity Changes]
        F --> G[Avoid Rapid Switching]
        G --> H[Visual Stability]
    end
    
    style C fill:#4ECDC4
    style F fill:#FFD93D
```

### 📊 Direction Confidence Metrics

```rust
struct DirectionConfidence {
    primary_direction: CompassDirection,
    confidence_level: f32,  // 0.0 to 1.0
    signal_strength: f32,    // Accelerometer magnitude
    noise_level: f32,        // Variation in readings
}

impl DirectionConfidence {
    fn calculate(accel_data: &[AccelerometerData; 8]) -> Self {
        // Calculate average direction
        let directions: Vec<CompassDirection> = accel_data.iter()
            .map(|data| calculate_direction(data))
            .collect();
        
        // Find most common direction
        let mut direction_counts = [0u8; 10];
        for dir in &directions {
            direction_counts[*dir as usize] += 1;
        }
        
        let max_count = *direction_counts.iter().max().unwrap();
        let primary_idx = direction_counts.iter()
            .position(|&count| count == max_count)
            .unwrap();
        
        let confidence_level = max_count as f32 / directions.len() as f32;
        
        Self {
            primary_direction: CompassDirection::from(primary_idx),
            confidence_level,
            signal_strength: accel_data.iter()
                .map(|d| (d.x*d.x + d.y*d.y).sqrt())
                .sum::<f32>() / accel_data.len() as f32,
            noise_level: 0.1, // Placeholder calculation
        }
    }
}
```

---

## Complete Compass Implementation

### 🎯 Full Project Integration

```rust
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

// Type aliases (same as leveler project)
type LedPins = (PD12<Alternate<PushPull, 2>>, PD13<Alternate<PushPull, 2>>, 
                PD14<Alternate<PushPull, 2>>, PD15<Alternate<PushPull, 2>>);
type CompassPwm = Pwm<Timer4, (C1, C2, C3, C4), LedPins>;

// Direction enum (from previous slide)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompassDirection {
    Flat, East, Northeast, North, Northwest, West, Southwest, South, Southeast,
}

// Data structures
pub struct AccelerometerData { pub x: f32, pub y: f32, pub z: f32 }

// Simplified LIS3DSH driver (reuse from previous exercises)
pub struct LIS3DSH<SPI, CS> {
    spi: SPI, cs: CS,
}

impl<SPI, CS> LIS3DSH<SPI, CS>
where
    SPI: Transfer<u8>, CS: OutputPin,
{
    pub fn new(mut spi: SPI, mut cs: CS) -> Self {
        let mut lis3dsh = LIS3DSH { spi, cs };
        lis3dsh.write_register(0x20, 0x77); // 100Hz
        lis3dsh.write_register(0x24, 0x00); // ±2g
        assert!(lis3dsh.read_register(0x0F) == 0x3F);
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
        let scale = 0.001f32;
        AccelerometerData {
            x: x_raw as f32 * scale,
            y: y_raw as f32 * scale,
            z: z_raw as f32 * scale,
        }
    }
}

#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks (reuse from previous exercises)
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.use_hse(8.MHz()).sysclk(168.MHz()).pclk2(84.MHz()).freeze();
    
    // Configure LEDs
    let gpiod = dp.GPIOD.split();
    let led_pins = (
        gpiod.pd12.into_alternate_push_pull(), // North
        gpiod.pd13.into_alternate_push_pull(), // East
        gpiod.pd14.into_alternate_push_pull(), // South
        gpiod.pd15.into_alternate_push_pull(), // West
    );
    
    let timer = Timer::new(dp.TIM4, &clocks);
    let mut leds = timer.pwm(led_pins, &mut Some(1.kHz()));
    leds.enable();
    let max_duty = leds.get_max_duty();
    
    // Configure accelerometer (reuse from previous exercises)
    let gpioa = dp.GPIOA.split();
    let sclk = gpioa.pa5.into_alternate_push_pull();
    let miso = gpioa.pa6;
    let mosi = gpioa.pa7.into_alternate_push_pull();
    let cs = gpioa.pa4.into_push_pull_output();
    
    let spi = Spi::spi1(
        dp.SPI1, (sclk, miso, mosi),
        Mode { polarity: Polarity::IdleLow, phase: Phase::CaptureOnSecondTransition },
        1.mhz(), &clocks,
    );
    
    let mut accel = LIS3DSH::new(spi, cs);
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    loop {
        // Read accelerometer and calculate direction
        let accel_data = accel.read_acceleration();
        let direction = calculate_direction(&accel_data);
        
        // Update LED display
        update_compass_leds(&mut leds, direction, max_duty);
        
        delay.delay_ms(100u16); // 10Hz update rate
    }
}

fn calculate_direction(accel: &AccelerometerData) -> CompassDirection {
    use core::f32::consts::PI;
    
    // Check if board is tilted enough for direction
    if accel.z > -0.5 {
        return CompassDirection::Flat;
    }
    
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

fn update_compass_leds(leds: &mut CompassPwm, direction: CompassDirection, max_duty: u16) {
    // Clear all LEDs
    leds.set_duty_cycle(&mut [0, 0, 0, 0]);
    
    // Set LEDs based on direction
    let (n, e, s, w) = match direction {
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
    
    leds.set_duty_cycle(&mut [n, e, s, w]);
}
```

---

## Testing and Calibration

### 🎯 Compass Testing Procedure

```mermaid
graph TD
    subgraph "Calibration Steps"
        A[Hold Board Vertical] --> B[Point North]
        B --> C[Verify North LED]
        C --> D[Rotate 90°]
        D --> E[Verify East LED]
        E --> F[Complete Circle]
        F --> G[Test Diagonals]
    end
    
    subgraph "Direction Verification"
        H[North Pointing] --> I[North LED Bright]
        J[East Pointing] --> K[East LED Bright]
        L[South Pointing] --> M[South LED Bright]
        N[West Pointing] --> O[West LED Bright]
    end
    
    C --> H
    E --> J
    F --> L
    F --> N
    
    style C fill:#4ECDC4
    style I fill:#FFD93D
```

### 📊 Compass Test Cases

| **Board Position** | **Expected Direction** | **Active LEDs** | **Verification** |
|-------------------|------------------------|-----------------|-----------------|
| **Pointing North** | North | North LED only | ✅ Single LED |
| **Pointing Northeast** | Northeast | North + East | ✅ Both LEDs |
| **Pointing East** | East | East LED only | ✅ Single LED |
| **Pointing Southeast** | Southeast | South + East | ✅ Both LEDs |
| **Pointing South** | South | South LED only | ✅ Single LED |
| **Pointing Southwest** | Southwest | South + West | ✅ Both LEDs |
| **Pointing West** | West | West LED only | ✅ Single LED |
| **Pointing Northwest** | Northwest | North + West | ✅ Both LEDs |
| **Flat on Table** | Flat | None | ✅ All off |

### 🔍 Troubleshooting Guide

```mermaid
graph TD
    subgraph "Common Issues"
        A[Wrong Direction] --> B[Check Angle Calculation]
        C[Multiple LEDs] --> D[Verify Threshold Values]
        E[No LEDs] --> F[Check Tilt Detection]
        G[LED Flickering] --> H[Increase Filtering]
    end
    
    subgraph "Solutions"
        B --> I["Verify atan2(y, x) order"]
        D --> J[Adjust magnitude threshold]
        F --> K[Check Z-axis value]
        H --> L[Add stability filtering]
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

### 🎯 Calibration and Fine-tuning

```rust
struct CompassCalibration {
    magnitude_threshold: f32,    // Minimum tilt for direction
    diagonal_intensity: f32,    // LED brightness for diagonals
    flat_threshold: f32,        // Z-axis threshold for "flat"
    angle_offset: f32,          // Angle calibration offset
}

impl CompassCalibration {
    fn default() -> Self {
        Self {
            magnitude_threshold: 0.3,
            diagonal_intensity: 0.8,
            flat_threshold: -0.5,
            angle_offset: 0.0,
        }
    }
    
    fn from_angle_offset(offset_degrees: f32) -> Self {
        Self {
            angle_offset: offset_degrees,
            ..Self::default()
        }
    }
}
```

### 🎉 Success Criteria

When this project runs:
- Single LEDs light up for cardinal directions (N, E, S, W)
- Two LEDs light up for diagonal directions (NE, SE, SW, NW)
- LEDs are off when board is flat
- Direction is accurate when board is tilted on edge
- Smooth transitions between directions
- Stable indication without flickering

---

## 🎯 Exercise: Compass Project

### ✅ Tasks:
1. Complete TODO sections in `src/main.rs`
2. Implement direction calculation from X/Y acceleration
3. Create LED mapping for 8 compass directions
4. Add diagonal direction support
5. Implement intensity control and filtering
6. Test with `cargo check` and `cargo build`

### 🎉 Expected Result:
A working compass that indicates direction using the 4 LEDs when the board is tilted!

---
