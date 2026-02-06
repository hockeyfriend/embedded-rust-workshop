# 🎯 Topic 5: Accelerometer - LIS3DSH Sensor Reading

---

## Slide 1/6: Accelerometer Fundamentals

### 🎯 What is an Accelerometer?

An accelerometer measures **proper acceleration** - the acceleration experienced relative to freefall.

```mermaid
graph TD
    subgraph "Physical Principles"
        A[Mass-Spring System] --> B[Capacitive Sensing]
        B --> C[Voltage Output]
        C --> D[Digital Conversion]
    end
    
    subgraph "Measurement Axes"
        E[X-Axis] --> F[Lateral Acceleration]
        G[Y-Axis] --> H[Forward Acceleration]
        I[Z-Axis] --> J[Vertical Acceleration]
    end
    
    D --> E
    D --> G
    D --> I
    
    style A fill:#FF6B6B
    style J fill:#98FB98
```

### 📊 LIS3DSH Sensor Specifications

| **Parameter** | **Value** | **Significance** |
|---------------|-----------|------------------|
| **Sensitivity** | ±2g/±4g/±8g/±16g | Configurable range |
| **Resolution** | 16-bit | High precision |
| **Interface** | SPI/I2C | Communication protocol |
| **Data Rate** | 3.125 Hz - 1.6 kHz | Sample frequency |
| **Power** | Low power mode | Battery efficiency |

### 🎛️ Accelerometer Applications

```mermaid
graph LR
    subgraph "Use Cases"
        A[Orientation Detection] --> B[Screen Rotation]
        C[Motion Detection] --> D[Activity Monitoring]
        E[Tilt Sensing] --> F[Level Instruments]
        G[Vibration Analysis] --> H[Machine Monitoring]
        I[Free-fall Detection] --> J[Drop Protection]
    end
    
    style A fill:#4ECDC4
    style C fill:#45B7D1
    style E fill:#96CEB4
    style G fill:#FF6B6B
    style I fill:#FFD93D
```

### 🌍 Coordinate System

```mermaid
graph TD
    subgraph "3D Accelerometer Axes"
        X[X-Axis] --> |+X| X1[Right/Forward]
        X --> |-X| X2[Left/Backward]
        Y[Y-Axis] --> |+Y| Y1[Forward/Up]
        Y --> |-Y| Y2[Backward/Down]
        Z[Z-Axis] --> |+Z| Z1[Up/Out of board]
        Z --> |-Z| Z2[Down/Into board]
    end
    
    subgraph "Gravity Vector (at rest)"
        G[Gravity = 1g] --> Z
    end
```

---

## Slide 2/6: SPI Communication Protocol

### 🎯 SPI Fundamentals

SPI (Serial Peripheral Interface) is a **synchronous serial communication** protocol for short-distance communication.

```mermaid
graph TD
    subgraph "SPI Bus"
        A[Master] --> B[SCLK - Clock]
        A --> C[MOSI - Master Out]
        D[MISO - Master In] --> A
        A --> E[CS - Chip Select]
    end
    
    subgraph "LIS3DSH Connection"
        F[STM32F407] --> G[SPI Interface]
        G --> H[LIS3DSH Sensor]
        I[GPIO Pin] --> J[CS Line]
    end
    
    F --> G
    I --> J
    
    style A fill:#FF6B6B
    style H fill:#98FB98
```

### 📝 SPI Communication Pattern

```mermaid
sequenceDiagram
    participant M as Master (STM32)
    participant CS as Chip Select
    participant S as Slave (LIS3DSH)
    
    Note over M,S: Register Read Operation
    M->>CS: Pull CS Low
    M->>S: Send Register Address + Read Bit
    S-->>M: Send Register Data
    M->>CS: Pull CS High
    
    Note over M,S: Register Write Operation  
    M->>CS: Pull CS Low
    M->>S: Send Register Address + Data
    M->>CS: Pull CS High
```

### 🎛️ SPI Configuration Parameters

| **Parameter** | **Setting** | **Purpose** |
|---------------|-------------|-------------|
| **Clock Polarity (CPOL)** | 0 | Clock idle low |
| **Clock Phase (CPHA)** | 1 | Data captured on falling edge |
| **Data Size** | 8 bits | Standard SPI |
| **Bit Order** | MSB first | LIS3DSH specification |
| **Frequency** | 1-10 MHz | Sensor max speed |

### 📊 LIS3DSH SPI Commands

```mermaid
graph LR
    subgraph "Read Operation"
        A[Register Address] --> B[Set MSB = 1]
        B --> C[Send Address]
        C --> D[Receive Data]
    end
    
    subgraph "Write Operation"
        E[Register Address] --> F[MSB = 0]
        F --> G[Send Address + Data]
    end
    
    style B fill:#FF6B6B
    style F fill:#4ECDC4
```

---

## Slide 3/6: LIS3DSH Register Map

### 🎯 Key LIS3DSH Registers

```mermaid
graph TD
    subgraph "Configuration Registers"
        A[0x20 - CTRL_REG4] --> B[Output Data Rate]
        C[0x21 - CTRL_REG5] --> D[Anti-aliasing Filter]
        E[0x24 - CTRL_REG6] --> F[Full Scale Range]
    end
    
    subgraph "Data Registers"
        G[0x28 - OUT_X_L] --> H[X-Axis Low Byte]
        I[0x29 - OUT_X_H] --> J[X-Axis High Byte]
        K[0x2A - OUT_Y_L] --> L[Y-Axis Low Byte]
        M[0x2B - OUT_Y_H] --> N[Y-Axis High Byte]
        O[0x2C - OUT_Z_L] --> P[Z-Axis Low Byte]
        Q[0x2D - OUT_Z_H] --> R[Z-Axis High Byte]
    end
    
    B --> G
    D --> G
    F --> G
    
    style G fill:#98FB98
```

### 📋 Register Details

| **Register** | **Address** | **Purpose** | **Important Bits** |
|--------------|-------------|-------------|-------------------|
| **WHO_AM_I** | 0x0F | Device ID | Expected: 0x3F |
| **CTRL_REG4** | 0x20 | Output data rate | Bits 7:4 = ODR |
| **CTRL_REG5** | 0x21 | Anti-aliasing | Bits 7:4 = Filter |
| **CTRL_REG6** | 0x24 | Full scale | Bits 5:4 = ±2g/±4g/±8g/±16g |
| **OUT_X_L/H** | 0x28-0x29 | X-axis data | 16-bit signed |
| **OUT_Y_L/H** | 0x2A-0x2B | Y-axis data | 16-bit signed |
| **OUT_Z_L/H** | 0x2C-0x2D | Z-axis data | 16-bit signed |

### 🎛️ Configuration Examples

```rust
// Configure for 100Hz data rate, ±2g range
fn configure_lis3dsh() {
    // Enable accelerometer, 100Hz ODR
    write_register(0x20, 0x77); // 100Hz, all axes enabled
    
    // Set full scale to ±2g
    write_register(0x24, 0x00); // ±2g range
    
    // Verify device ID
    let device_id = read_register(0x0F);
    assert!(device_id == 0x3F);
}
```

### 📊 Data Conversion

```rust
// Convert 16-bit raw data to acceleration in g
fn raw_to_acceleration(raw_value: i16, scale: f32) -> f32 {
    // Scale factors for different ranges:
    // ±2g: 0.001f per LSB
    // ±4g: 0.002f per LSB  
    // ±8g: 0.004f per LSB
    // ±16g: 0.012f per LSB
    
    raw_value as f32 * scale
}

// Example usage
let x_raw = read_acceleration_axis(0x28); // Read X-axis
let x_g = raw_to_acceleration(x_raw, 0.001); // Convert to g
```

---

## Slide 4/6: HAL SPI Implementation

### 🎯 STM32F407 SPI Configuration

```mermaid
graph TD
    subgraph "SPI1 Configuration"
        A[Enable SPI1 Clock] --> B[Configure GPIO Pins]
        B --> C[Set SPI Parameters]
        C --> D[Initialize SPI]
        D --> E[Configure Chip Select]
    end
    
    subgraph "GPIO Pin Mapping"
        F[PA5] --> SCLK
        G[PA6] --> MISO
        H[PA7] --> MOSI
        I[PA4] --> CS
    end
    
    B --> F
    B --> G
    B --> H
    B --> I
    
    style D fill:#98FB98
    style I fill:#FF6B6B
```

### 📝 SPI HAL Implementation

```rust
use stm32f4xx_hal::{
    gpio::{gpioa::{PA4, PA5, PA6, PA7}, Alternate, Input, Output, PushPull},
    hal::{blocking::spi::Transfer, digital::v2::OutputPin},
    prelude::*,
    spi::{Spi, Mode, Phase, Polarity},
    stm32,
};

// Type aliases for LIS3DSH connection
type SpiPins = (
    PA5<Alternate<PushPull, 5>>, // SCLK
    PA6<Input<PushPull>>,        // MISO  
    PA7<Alternate<PushPull, 5>>, // MOSI
);
type CsPin = PA4<Output<PushPull>>;
type Lis3dshSpi = Spi<SPI1, SpiPins>;

fn configure_spi() -> (Lis3dshSpi, CsPin) {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .pclk2(84.MHz()) // SPI1 on APB2
        .freeze();
    
    // Configure GPIO pins for SPI1
    let gpioa = dp.GPIOA.split();
    
    // SPI1 pins
    let sclk = gpioa.pa5.into_alternate_push_pull();
    let miso = gpioa.pa6;
    let mosi = gpioa.pa7.into_alternate_push_pull();
    
    // Chip select pin (manual control)
    let mut cs = gpioa.pa4.into_push_pull_output();
    cs.set_high().unwrap(); // CS active low
    
    // Configure SPI1
    let spi = Spi::spi1(
        dp.SPI1,
        (sclk, miso, mosi),
        Mode {
            polarity: Polarity::IdleLow,   // CPOL = 0
            phase: Phase::CaptureOnSecondTransition, // CPHA = 1
        },
        1.mhz(), // 1MHz SPI clock
        &clocks,
    );
    
    (spi, cs)
}
```

### 🔍 SPI Communication Functions

```rust
use nb::block;

impl LIS3DSH {
    // Read register from sensor
    fn read_register(&mut self, address: u8) -> u8 {
        let mut write_buffer = [address | 0x80, 0x00]; // Set read bit
        let mut read_buffer = [0u8; 2];
        
        self.cs.set_low().unwrap();
        block!(self.spi.transfer(&mut write_buffer, &mut read_buffer)).unwrap();
        self.cs.set_high().unwrap();
        
        read_buffer[1] // Return received data
    }
    
    // Write register to sensor
    fn write_register(&mut self, address: u8, data: u8) {
        let write_buffer = [address & 0x7F, data]; // Clear read bit
        let mut read_buffer = [0u8; 2];
        
        self.cs.set_low().unwrap();
        block!(self.spi.transfer(&mut write_buffer, &mut read_buffer)).unwrap();
        self.cs.set_high().unwrap();
    }
    
    // Read 16-bit axis data
    fn read_axis(&mut self, low_address: u8) -> i16 {
        let low = self.read_register(low_address);
        let high = self.read_register(low_address + 1);
        ((high as i16) << 8) | (low as i16)
    }
}
```

---

## Slide 5/6: Accelerometer Data Processing

### 🎯 Reading Acceleration Data

```mermaid
graph TD
    subgraph "Data Acquisition"
        A[Configure Sensor] --> B[Read X Register]
        B --> C[Read Y Register]
        C --> D[Read Z Register]
        D --> E[Convert to g Units]
    end
    
    subgraph "Data Processing"
        E --> F[Apply Calibration]
        F --> G[Calculate Magnitude]
        G --> H[Detect Events]
    end
    
    H --> I[Update Application]
    
    style A fill:#FF6B6B
    style I fill:#98FB98
```

### 📝 Complete Data Reading Implementation

```rust
pub struct AccelerometerData {
    pub x: f32, // X-axis acceleration in g
    pub y: f32, // Y-axis acceleration in g  
    pub z: f32, // Z-axis acceleration in g
}

impl LIS3DSH {
    pub fn read_acceleration(&mut self) -> AccelerometerData {
        // Read raw 16-bit values from sensor
        let x_raw = self.read_axis(0x28); // OUT_X_L/H
        let y_raw = self.read_axis(0x2A); // OUT_Y_L/H
        let z_raw = self.read_axis(0x2C); // OUT_Z_L/H
        
        // Convert to g units (assuming ±2g range)
        let scale = 0.001f32; // 1mg per LSB at ±2g
        let x = x_raw as f32 * scale;
        let y = y_raw as f32 * scale;
        let z = z_raw as f32 * scale;
        
        AccelerometerData { x, y, z }
    }
    
    pub fn calculate_magnitude(&self, data: &AccelerometerData) -> f32 {
        (data.x * data.x + data.y * data.y + data.z * data.z).sqrt()
    }
    
    pub fn detect_orientation(&self, data: &AccelerometerData) -> &str {
        const TILT_THRESHOLD: f32 = 0.7; // g
        
        if data.z > TILT_THRESHOLD {
            "Face Up"
        } else if data.z < -TILT_THRESHOLD {
            "Face Down"  
        } else if data.x > TILT_THRESHOLD {
            "Tilt Right"
        } else if data.x < -TILT_THRESHOLD {
            "Tilt Left"
        } else if data.y > TILT_THRESHOLD {
            "Tilt Forward"
        } else if data.y < -TILT_THRESHOLD {
            "Tilt Backward"
        } else {
            "On Side"
        }
    }
}
```

### 📊 Data Filtering and Averaging

```rust
pub struct AccelerometerFilter {
    filter_buffer: [AccelerometerData; 4],
    filter_index: usize,
}

impl AccelerometerFilter {
    pub fn new() -> Self {
        Self {
            filter_buffer: [AccelerometerData { x: 0.0, y: 0.0, z: 0.0 }; 4],
            filter_index: 0,
        }
    }
    
    pub fn update(&mut self, new_data: AccelerometerData) -> AccelerometerData {
        self.filter_buffer[self.filter_index] = new_data;
        self.filter_index = (self.filter_index + 1) % 4;
        
        // Calculate moving average
        let mut sum = AccelerometerData { x: 0.0, y: 0.0, z: 0.0 };
        for sample in &self.filter_buffer {
            sum.x += sample.x;
            sum.y += sample.y;
            sum.z += sample.z;
        }
        
        AccelerometerData {
            x: sum.x / 4.0,
            y: sum.y / 4.0,
            z: sum.z / 4.0,
        }
    }
}
```

---

## Slide 6/6: Complete Accelerometer Example

### 🎯 Full LIS3DSH Implementation

```rust
#![no_std]
#![no_main]

use panic_halt as _;

use stm32f4xx_hal::{
    gpio::{gpioa::{PA4, PA5, PA6, PA7}, Alternate, Input, Output, PushPull},
    hal::{blocking::spi::Transfer, digital::v2::OutputPin},
    prelude::*,
    spi::{Spi, Mode, Phase, Polarity},
    stm32,
    timer::{Timer, Delay},
};

use cortex_m_rt::entry;
use nb::block;

// Type aliases
type SpiPins = (PA5<Alternate<PushPull, 5>>, PA6<Input<PushPull>>, PA7<Alternate<PushPull, 5>>);
type CsPin = PA4<Output<PushPull>>;
type Lis3dshSpi = Spi<SPI1, SpiPins>;

pub struct AccelerometerData {
    pub x: f32,
    pub y: f32, 
    pub z: f32,
}

pub struct LIS3DSH {
    spi: Lis3dshSpi,
    cs: CsPin,
}

impl LIS3DSH {
    pub fn new(spi: Lis3dshSpi, cs: CsPin) -> Self {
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
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .pclk2(84.MHz())
        .freeze();
    
    // Configure SPI1 and CS
    let gpioa = dp.GPIOA.split();
    let sclk = gpioa.pa5.into_alternate_push_pull();
    let miso = gpioa.pa6;
    let mosi = gpioa.pa7.into_alternate_push_pull();
    let cs = gpioa.pa4.into_push_pull_output();
    
    let spi = Spi::spi1(
        dp.SPI1,
        (sclk, miso, mosi),
        Mode { polarity: Polarity::IdleLow, phase: Phase::CaptureOnSecondTransition },
        1.mhz(),
        &clocks,
    );
    
    // Create delay for timing
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    // Initialize accelerometer
    let mut accel = LIS3DSH::new(spi, cs);
    
    loop {
        let data = accel.read_acceleration();
        
        // In a real application, you would process this data
        // For now, we just continuously read
        
        delay.delay_ms(10u16); // 100Hz sampling
    }
}
```

### 🎯 Success Criteria

When this code runs:
- SPI communication is established with LIS3DSH
- Device ID verification passes (0x3F)
- Acceleration data is read continuously
- Data is properly converted to g units
- Sampling rate is maintained at ~100Hz

### 📊 Expected Output Values

At rest, with board flat:
- **X**: ~0.000g (horizontal)
- **Y**: ~0.000g (horizontal)  
- **Z**: ~1.000g (gravity, pointing up)

When tilted, values change proportionally to tilt angle.

---

## 🎯 Exercise: Accelerometer Reading

**Navigate to:** 📁 [exercises/04-accelerometer-read](../../exercises/04-accelerometer-read/)

### ✅ Tasks:
1. Complete TODO sections in `src/main.rs`
2. Configure SPI1 for LIS3DSH communication
3. Implement register read/write functions
4. Read X/Y/Z acceleration data
5. Convert raw data to g units
6. Test with `cargo check` and `cargo build`

### 🎉 Expected Result:
Continuous accelerometer data reading with proper SPI communication!

---

> **🎓 Next**: Project 1 - Breathing LED with PWM