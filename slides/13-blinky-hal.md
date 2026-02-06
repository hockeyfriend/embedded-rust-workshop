# 💡 Blinky Project with HAL - Step by Step

---

## Project Structure and Dependencies

### 🎯 Understanding the Embedded Project Structure

```mermaid
graph TD
    A[Project Root] --> B[Cargo.toml]
    A --> C[src/]
    A --> D[.cargo/]
    A --> E[Embed.toml]
    
    B --> F[dependencies]
    B --> G["edition = "2021""]
    B --> H["crate-type = [rlib]"]
    
    C --> I[main.rs - Entry Point]
    C --> J[interrupt.rs - Optional]
    
    D --> K[config.toml - Target Settings]
    
    style B fill:#98FB98
    style C fill:#FFB6C1
```

### 📝 Complete Cargo.toml for Blinky

```toml
[package]
name = "blinky-hal"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = "0.7"
cortex-m-rt = "0.7"
embedded-hal = "0.2.7"
panic-halt = "0.2"
nb = "1.0"
stm32f4xx-hal = { version = "0.17", features = ["stm32f407", "rt"] }

# Optional for logging
defmt = "0.3"
defmt-rtt = "0.4"

# Optional for development
cortex-m-semihosting = "0.5"

[[bin]]
name = "blinky-hal"
path = "src/main.rs"
```

### 🎯 Key Dependencies Explained

| **Crate** | **Purpose in Blinky** | **Why Needed** |
|-----------|----------------------|-----------------|
| **cortex-m** | CPU utilities | Delay functions, CPU control |
| **cortex-m-rt** | Runtime support | Entry point, reset handler |
| **stm32f4xx-hal** | Hardware abstraction | GPIO, clock configuration |
| **panic-halt** | Panic handling | Simple halt on panic |
| **embedded-hal** | Trait definitions | Standard hardware interfaces |

---

## Entry Point and Basic Structure

### 🎯 The Embedded Entry Point

```rust
#![no_std]  // Don't link the Rust standard library
#![no_main] // Don't use the main entry point

use panic_halt as _;

// Import the HAL prelude for common traits
use stm32f4xx_hal::prelude::*;
use stm32f4xx_hal::stm32;

use cortex_m_rt::entry;

#[entry]  // This is the real entry point
fn main() -> ! {
    // Your embedded code here
    // The '!' means this function never returns
    
    loop {
        // Main application loop
    }
}
```

### 🔍 Breaking Down the Entry Point

```mermaid
graph LR
    A["#![no_std] "] --> B[No std library]
    C["#![no_main] "] --> D[Custom entry point]
    E["#[entry] "] --> F[cortex_m_rt main]
    G["fn main() -> !"] --> H[Never returns]
    
    B --> I[Smaller binary]
    D --> F
    F --> H
    H --> J[Infinite loop]
    
    style A fill:#FFB6C1
    style C fill:#FFB6C1
    style E fill:#98FB98
    style G fill:#98FB98
```

### 📚 Why No Standard Library?

| **Standard Library** | **No_std Embedded** |
|----------------------|---------------------|
| ❌ Dynamic memory allocation | ✅ Static memory only |
| ❌ File I/O, networking | ✅ Hardware-specific I/O |
| ❌ Collections requiring heap | ✅ Stack-based data |
| ❌ System calls | ✅ Direct hardware access |
| ❌ Runtime overhead | ✅ Zero-cost abstractions |

### 🎯 Basic Structure Pattern

```rust
#![no_std]
#![no_main]

use panic_halt as _;
use cortex_m_rt::entry;

#[entry]
fn main() -> ! {
    // 1. Initialize peripherals
    // 2. Configure GPIO
    // 3. Main application logic
    
    loop {
        // 4. Repeat forever
    }
}
```

---

## Clock Configuration with RCC

### 🎯 Understanding the Clock System

```mermaid
graph TD
    A[External Crystal 8MHz] --> B[PLL]
    B --> C[System Clock 168MHz]
    C --> D[APB1 Bus 42MHz]
    C --> E[APB2 Bus 84MHz]
    C --> F[AHB Bus 168MHz]
    
    D --> G[GPIO Peripherals]
    E --> G
    F --> G
    
    style C fill:#98FB98
    style G fill:#FFB6C1
```

### 📝 Clock Configuration with HAL

```rust
use stm32f4xx_hal::{
    prelude::*,
    stm32,
    rcc::{Rcc, Clocks},
};

fn configure_clocks() -> Clocks {
    let dp = stm32::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();
    
    // Create RCC configuration
    let rcc = dp.RCC.constrain();
    
    // Configure clocks: 168MHz system clock from 8MHz external crystal
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())  // Use external 8MHz crystal
        .sysclk(168.MHz()) // System clock 168MHz
        .pclk1(42.MHz())   // APB1 clock 42MHz  
        .pclk2(84.MHz())   // APB2 clock 84MHz
        .freeze();
    
    clocks
}
```

### 🔍 Clock Configuration Explained

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant RCC as RCC HAL
    participant PLL as PLL
    participant System as System Clock
    
    Dev->>RCC: take().constrain()
    Dev->>RCC: use_hse(8MHz)
    RCC->>PLL: Configure PLL multiplier
    Dev->>RCC: sysclk(168MHz)
    PLL->>System: Generate 168MHz
    Dev->>RCC: freeze()
    RCC-->>Dev: Return Clocks struct
```

### ⚡ Clock Tree for STM32F407

| **Clock Source** | **Frequency** | **Uses** |
|------------------|---------------|----------|
| **HSI** | 16MHz | Internal RC, less accurate |
| **HSE** | 8MHz (external) | Crystal, accurate timing |
| **PLL** | Up to 168MHz | Main system clock |
| **LSI** | 32kHz | Watchdog, RTC backup |
| **LSE** | 32.768kHz | RTC primary |

### 🎯 Best Practices

✅ **Use external crystal** for accurate timing  
✅ **Configure all bus clocks** appropriately  
✅ **Clock freeze** after configuration  
✅ **Check clock frequencies** match peripheral requirements  

---

## GPIO Configuration Step by Step

### 🎯 STM32F407-Discovery LED Layout

```mermaid
graph TD
    subgraph "Discovery Board LEDs"
        LD12[LD12 - North] --> PD12
        LD13[LD13 - East]  --> PD13
        LD14[LD14 - South] --> PD14
        LD15[LD15 - West]  --> PD15
    end
    
    subgraph "GPIO Port D"
        PD12[Pin 12]
        PD13[Pin 13] 
        PD14[Pin 14]
        PD15[Pin 15]
    end
    
    LD12 --> PD12
    LD13 --> PD13
    LD14 --> PD14
    LD15 --> PD15
    
    style LD12 fill:#FF6B6B
    style LD13 fill:#4ECDC4
    style LD14 fill:#45B7D1
    style LD15 fill:#96CEB4
```

### 📝 Step-by-Step GPIO Configuration

```rust
use stm32f4xx_hal::{
    gpio::{Gpiod, Output, PushPull},
    prelude::*,
    stm32,
};

fn configure_gpio() -> Gpiod {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Take ownership of GPIO Port D
    let gpiod = dp.GPIOD.split();
    
    gpiod
}
```

### 🔍 Understanding GPIO Split

```rust
// The split() method consumes the GPIO port and returns individual pins
let gpiod = dp.GPIOD.split();

// Now you can configure individual pins
let led_north = gpiod.pd12.into_push_pull_output();
let led_east  = gpiod.pd13.into_push_pull_output();
let led_south = gpiod.pd14.into_push_pull_output();
let led_west  = gpiod.pd15.into_push_pull_output();
```

### 📚 GPIO Pin Configuration Options

```rust
// Output configurations
.into_push_pull_output()  // Standard push-pull
.into_open_drain_output() // Open-drain output
.into_floating_output()    // No pull-up/pull-down

// Input configurations  
.into_floating_input()     // No pull-up/pull-down
.into_pull_up_input()     // Internal pull-up resistor
.into_pull_down_input()   // Internal pull-down resistor

// Alternate functions (for UART, SPI, I2C, etc.)
.into_alternate::<1, OpenDrain>() // Alternate function 1, open-drain
```

### 🎯 Complete GPIO Setup

```rust
#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Configure clocks first
    let rcc = dp.RCC.constrain();
    let _clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .freeze();
    
    // Configure GPIO
    let gpiod = dp.GPIOD.split();
    
    // Configure all 4 LEDs
    let mut led_north = gpiod.pd12.into_push_pull_output();
    let mut led_east  = gpiod.pd13.into_push_pull_output();
    let mut led_south = gpiod.pd14.into_push_pull_output();
    let mut led_west  = gpiod.pd15.into_push_pull_output();
    
    loop {
        // LED control will go here
    }
}
```

---

## The Delay Trait and Timing

### 🎯 Understanding Embedded Timing

```mermaid
graph TD
    subgraph "Timing Sources"
        A[CPU Cycle Counting] --> B[Simple Delay]
        C[TIM Timer] --> D[Precise Delay]
        E[System Tick] --> F[Cortex-m Delay]
    end
    
    subgraph "Accuracy Levels"
        G[Basic] --> B
        H[Good] --> F
        I[Precise] --> D
    end
    
    style B fill:#FFB6C1
    style F fill:#98FB98
    style D fill:#4ECDC4
```

### 📝 The Delay Trait Implementation

```rust
use stm32f4xx_hal::{
    prelude::*,
    timer::{Timer, Delay},
    stm32,
};

fn create_delay(clocks: &stm32f4xx_hal::rcc::Clocks) -> Delay<TIM2> {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Create delay from TIM2 timer
    let timer = Timer::new(dp.TIM2, clocks);
    timer.delay()
}
```

### 🔍 How HAL Delay Works

```mermaid
sequenceDiagram
    participant App as Application
    participant Delay as HAL Delay
    participant Timer as Hardware Timer
    participant CPU as Cortex-M CPU
    
    App->>Delay: delay_ms(1000)
    Delay->>Timer: Configure for 1 second
    Delay->>CPU: Start timer counting
    CPU-->>Delay: Timer finished
    Delay-->>App: Return (1 second elapsed)
```

### 📚 Different Delay Methods

```rust
// Method 1: HAL Delay (Recommended)
let mut delay = timer.delay();
delay.delay_ms(1000u16);

// Method 2: CPU cycle counting (less accurate)
let start = cortex_m::Peripherals::take().unwrap().DWT.cyccnt.read();
while cortex_m::Peripherals::take().unwrap().DWT.cyccnt.read() - start < 168_000_000 {}

// Method 3: Simple loop (not accurate)
for _ in 0..1_000_000 {
    cortex_m::asm::nop();
}
```

### ⚡ Delay Performance Comparison

| **Method** | **Accuracy** | **CPU Usage** | **Power** | **Complexity** |
|-----------|--------------|---------------|-----------|----------------|
| **HAL Timer** | Excellent | Low | Low | Simple |
| **DWT Counter** | Very Good | Low | Medium | Medium |
| **Loop Delay** | Poor | High | High | Simple |

### 🎯 Complete Delay Integration

```rust
#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();
    
    // Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())
        .sysclk(168.MHz())
        .freeze();
    
    // Configure GPIO
    let gpiod = dp.GPIOD.split();
    let mut led_north = gpiod.pd12.into_push_pull_output();
    
    // Configure delay
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    loop {
        led_north.toggle();
        delay.delay_ms(500u16); // 500ms delay
    }
}
```

---

## Writing the Blinky Loop

### 🎯 Main Application Loop Structure

```mermaid
graph TD
    A[Start Loop] --> B[Toggle LED]
    B --> C[Wait/Delay]
    C --> D{Loop Forever?}
    D -->|Yes| B
    D -->|No| E[Never exits]
    E --> D
    
    style A fill:#FF6B6B
    style E fill:#98FB98
```

### 📝 Basic Blinky Loop

```rust
use embedded_hal::digital::v2::ToggleableOutputPin;

#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // Setup code (clocks, GPIO, delay)
    // ... (from previous slides)
    
    loop {
        // Toggle the LED state
        led_north.toggle().unwrap_or_else(|_| ());
        
        // Wait for 500 milliseconds
        delay.delay_ms(500u16);
    }
}
```

### 🔍 Understanding the toggle() Method

```rust
// The toggle() method comes from embedded-hal trait
trait ToggleableOutputPin {
    type Error;
    
    // Toggle the pin state: HIGH -> LOW, LOW -> HIGH
    fn toggle(&mut self) -> Result<(), Self::Error>;
}

// In our case:
led_north.toggle(); // HIGH -> LOW
led_north.toggle(); // LOW  -> HIGH
led_north.toggle(); // HIGH -> LOW
```

### 📚 Alternative LED Control Methods

```rust
// Method 1: Toggle (used in workshop)
led.toggle();

// Method 2: Direct control
if led.is_set_high().unwrap() {
    led.set_low().unwrap();
} else {
    led.set_high().unwrap();
}

// Method 3: Using state variable
let mut led_state = false;
loop {
    led_state = !led_state;
    if led_state {
        led.set_high().unwrap();
    } else {
        led.set_low().unwrap();
    }
    delay.delay_ms(500u16);
}
```

### 🎯 Multiple LED Patterns

```rust
#[entry]
fn main() -> ! {
    // Setup code...
    
    loop {
        // Pattern 1: Sequential blinking
        led_north.set_high().unwrap();
        delay.delay_ms(100u16);
        led_north.set_low().unwrap();
        led_east.set_high().unwrap();
        delay.delay_ms(100u16);
        led_east.set_low().unwrap();
        led_south.set_high().unwrap();
        delay.delay_ms(100u16);
        led_south.set_low().unwrap();
        led_west.set_high().unwrap();
        delay.delay_ms(100u16);
        led_west.set_low().unwrap();
        
        delay.delay_ms(300u16); // Pause between cycles
    }
}
```

---

## Complete Blinky Implementation

### 🎯 Putting It All Together

```rust
#![no_std]
#![no_main]

use panic_halt as _;

use stm32f4xx_hal::{
    prelude::*,
    timer::{Timer, Delay},
    stm32,
};
use cortex_m_rt::entry;
use embedded_hal::digital::v2::ToggleableOutputPin;

#[entry]
fn main() -> ! {
    // 1. Take peripherals
    let dp = stm32::Peripherals::take().unwrap();
    
    // 2. Configure clocks
    let rcc = dp.RCC.constrain();
    let clocks = rcc
        .cfgr
        .use_hse(8.MHz())      // Use external 8MHz crystal
        .sysclk(168.MHz())     // System clock 168MHz
        .pclk1(42.MHz())       // APB1 clock 42MHz
        .pclk2(84.MHz())       // APB2 clock 84MHz
        .freeze();
    
    // 3. Configure GPIO
    let gpiod = dp.GPIOD.split();
    let mut led_north = gpiod.pd12.into_push_pull_output();
    
    // 4. Configure delay
    let mut delay = Timer::new(dp.TIM2, &clocks).delay();
    
    // 5. Main application loop
    loop {
        // Toggle LED
        led_north.toggle().unwrap_or_else(|_| ());
        
        // Wait 500ms
        delay.delay_ms(500u16);
    }
}
```

### 🔍 Code Flow Analysis

```mermaid
graph TD
    A["#[entry] main()"] --> B[Take Peripherals]
    B --> C[Configure Clocks]
    C --> D[Split GPIO]
    D --> E[Configure LED Pin]
    E --> F[Create Timer]
    F --> G[Enter infinite loop]
    G --> H[Toggle LED]
    H --> I[Delay 500ms]
    I --> H
    
    style A fill:#FF6B6B
    style G fill:#98FB98
```

### 📚 Understanding Each Component

| **Section** | **Purpose** | **Key Points** |
|-------------|-------------|----------------|
| **Attributes** | `#![no_std]`, `#![no_main]` | No standard library, custom entry |
| **Imports** | HAL traits, types | Pull in required functionality |
| **Peripherals** | `take().unwrap()` | Unique ownership of hardware |
| **Clocks** | `constrain().cfgr.freeze()` | Configure system frequencies |
| **GPIO** | `split().into_push_pull_output()` | Configure LED pin |
| **Timer** | `Timer::new().delay()` | Create delay abstraction |
| **Loop** | `toggle().delay_ms()` | Main application logic |

---

## Building and Flashing

### 🎯 Build Process

```mermaid
graph LR
    A[cargo check] --> B[Compilation Check]
    B --> C[cargo build]
    C --> D[Create Binary]
    D --> E[cargo embed]
    E --> F[Flash Device]
    F --> G[Run Code]
    
    style A fill:#FFB6C1
    style C fill:#98FB98
    style E fill:#4ECDC4
```

### 📝 Build Commands

```bash
# 1. Check compilation (fastest)
cargo check

# 2. Build for target
cargo build

# 3. Build optimized version
cargo build --release

# 4. Flash and run (requires hardware)
cargo embed

# 5. Flash without running
cargo embed --chip STM32F407VGTx
```

### 🔍 Verification Steps

```bash
# Step 1: Verify target is installed
rustup target list --installed | grep thumbv7em-none-eabihf

# Step 2: Check project structure
tree
# Expected output:
# ├── Cargo.toml
# ├── .cargo/
# │   └── config.toml
# ├── Embed.toml
# ├── openocd.cfg
# └── src/
#     └── main.rs

# Step 3: Check dependencies
cargo tree

# Step 4: Verify configuration
cargo check --verbose
```

### 📚 Troubleshooting Common Issues

| **Issue** | **Cause** | **Solution** |
|-----------|-----------|--------------|
| **Target not found** | Missing target | `rustup target add thumbv7em-none-eabihf` |
| **Can't find HAL** | Wrong features | Add `features = ["stm32f407", "rt"]` |
| **Permission denied** | USB driver issue | Install ST-LINK drivers |
| **Chip not detected** | Hardware connection | Check USB cable, board power |
| **Clock configuration** | Wrong crystal frequency | Use HSE 8MHz for discovery board |

### 🎯 Success Criteria

✅ **cargo check** - No compilation errors  
✅ **cargo build** - Binary created successfully  
✅ **cargo embed** - Code flashes and runs  
✅ **LED blinking** - Hardware working correctly  

### 🚀 Advanced Verification

```bash
# Check binary size
arm-none-eabi-size target/thumbv7em-none-eabihf/debug/blinky-hal

# Expected output (approximate):
#   text    data     bss     dec     hex filename
#   2048       0    1024    3072     c00 blinky-hal

# Check memory usage
cargo readobj --bin blinky-hal -- --section-headers
```

---

## 🎯 Exercise: Complete Blinky Implementation

**Navigate to:** 📁 [exercises/02-blinky-hal](../../exercises/02-blinky-hal/)

### ✅ Tasks:
1. Complete the TODO sections in `src/main.rs`
2. Configure clocks properly for STM32F407
3. Set up GPIO for PD12 (North LED)
4. Implement timer-based delay
5. Write the main blink loop
6. Test with `cargo check` and `cargo build`

### 🎉 Expected Result:
A working blinky application that toggles the North LED every 500ms!

---

> **🎓 Next**: Understanding PWM for variable brightness control