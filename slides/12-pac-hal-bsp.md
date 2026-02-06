# 🏗️ Topic 2: PAC, HAL, and BSP Approaches

---

## Hardware Access Abstraction Levels

### 🎯 Three Approaches to Hardware Access

```mermaid
graph TD
    subgraph "Abstraction Levels"
        A[Application Code] --> B[ BSP Layer]
        B --> C[ HAL Layer]
        C --> D[ PAC Layer]
        D --> E[Hardware Registers]
    end
    
    subgraph "Responsibilities"  
        F[PAC - Direct Register Access]
        G[HAL - Trait-Based Abstractions]
        H[BSP - Board-Specific Convenience]
    end
    
    D --> F
    C --> G
    B --> H
    
    style A fill:#FFB6C1
    style E fill:#98FB98
```

### 📚 Comparison of Approaches

| **Approach** | **Abstraction** | **Control** | **Portability** | **Learning Curve** |
|-------------|----------------|-------------|-----------------|-------------------|
| **PAC** | None | Maximum | None | Steep |
| **HAL** | Moderate | High | Good | Medium |
| **BSP** | High | Moderate | Excellent | Easy |

### 🔄 When to Use Each Approach

```mermaid
graph LR
    subgraph "Use Cases"
        A[Performance Critical] --> B[PAC]
        C[Complex Peripherals] --> C1[PAC]
        D[General Applications] --> E[HAL]
        F[Rapid Prototyping] --> G[BSP]
        H[Learning Hardware] --> I[PAC]
        J[Production Code] --> K[HAL]
        L[Board Switching] --> M[BSP]
    end
    
    style B fill:#FF6B6B
    style E fill:#4ECDC4
    style G fill:#45B7D1
```

---

## PAC - Peripheral Access Crate

### 🎯 What is PAC?

PAC (Peripheral Access Crate) provides **direct, type-safe register access** generated from vendor SVD files.

#### Key Characteristics:
- **Zero abstractions** - Direct register manipulation
- **Type safety** - Correct bit patterns guaranteed
- **Volatile access** - Compiler optimizations handled
- **Generated from SVD** - Complete peripheral coverage

### 📝 PAC Example: GPIO Direct Control

```rust
use stm32f4::stm32f407::Peripherals;

fn main() -> ! {
    let dp = Peripherals::take().unwrap();
    let rcc = dp.RCC;
    let gpiod = dp.GPIOD;
    
    // Enable GPIOD clock (direct register access)
    rcc.ahb1enr.modify(|_, w| w.gpioden().enabled());
    
    // Configure PD12 as output (direct register access)
    gpiod.moder.modify(|_, w| w.moder12().output());
    
    // Set PD12 high (direct register access)
    gpiod.bsrr.write(|w| w.bs12().set());
    
    loop {
        // Toggle LED using direct register access
        gpiod.odr.modify(|r, w| w.odr12().bit(!r.odr12().bit()));
        cortex_m::asm::delay(8_000_000);
    }
}
```

### 🔍 PAC Advantages

✅ **Maximum Performance**: No abstraction overhead  
✅ **Complete Control**: Every register accessible  
✅ **Hardware Documentation**: Maps directly to reference manual  
✅ **Zero Dependencies**: Only generated code  

### ⚠️ PAC Challenges

❌ **Verbose**: Manual register manipulation  
❌ **Error-Prone**: Easy to miss required configuration steps  
❌ **Non-Portable**: Device-specific code  
❌ **Complex**: Requires deep hardware knowledge  

---

## HAL - Hardware Abstraction Layer

### 🎯 What is HAL?

HAL implements the **embedded-hal traits**, providing standardized APIs for common operations while maintaining hardware efficiency.

#### embedded-hal Trait Examples:

```rust
// Digital I/O traits
trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
}

trait InputPin {
    fn is_high(&self) -> bool;
    fn is_low(&self) -> bool;
}

// Serial communication
trait Read<u8> {
    fn read(&mut self) -> nb::Result<u8, Self::Error>;
}

trait Write<u8> {
    fn write(&mut self, byte: u8) -> nb::Result<(), Self::Error>;
}

// Timer/Counter
trait CountDown {
    type Time;
    fn start<T>(&mut self, count: T) -> T
    where
        T: Into<Self::Time>;
    fn wait(&mut self) -> nb::Result<(), Self::Error>;
}
```

### 📝 HAL Example: GPIO with embedded-hal

```rust
use stm32f4xx_hal::{
    gpio::{gpiod::PD12, Output, PushPull},
    prelude::*,
    stm32,
};

struct Blinky {
    led: PD12<Output<PushPull>>,
}

impl Blinky {
    fn new() -> Self {
        let dp = stm32::Peripherals::take().unwrap();
        let gpiod = dp.GPIOD.split();
        
        let led = gpiod.pd12.into_push_pull_output();
        Blinky { led }
    }
    
    fn toggle(&mut self) {
        self.led.toggle();
    }
}
```

### 🔍 HAL Advantages

✅ **Standardized API**: Same traits work across different MCUs  
✅ **Good Performance**: Minimal abstraction overhead  
✅ **Type Safety**: Correct usage enforced at compile time  
✅ **Portability**: Code can be reused with different HALs  

### ⚠️ HAL Challenges

❌ **Learning Curve**: Need to understand trait system  
❌ **Abstraction Leakage**: Sometimes need device-specific features  
❌ **Multiple Implementations**: Different quality across HALs  

---

## BSP - Board Support Package

### 🎯 What is BSP?

BSP provides **board-level abstractions** with pre-configured peripherals and convenience functions for specific development boards.

### 📁 Typical BSP Structure

```mermaid
graph TD
    A[Application Code] --> B["LED::new()"]
    A --> C["Button::new()"]
    A --> D["Accelerometer::new()"]
    
    B --> E[Pre-configured GPIO]
    C --> F[Pre-configured GPIO with Pull-up]
    D --> G[Pre-configured SPI + CS]
    
    E --> H[DP.PD12 Output]
    F --> I[DP.PA0 Input]
    G --> J[SPI1 + PA4 CS]
    
    style A fill:#FFB6C1
    style B fill:#98FB98
    style C fill:#98FB98
    style D fill:#98FB98
```

### 📝 BSP Example: STM32F407-Discovery LEDs

```rust
// hypothetical BSP structure
use stm32f4xx_hal::prelude::*;
use stm32f4xx_hal::stm32;

pub struct Leds {
    pub north: Led,
    pub east: Led,
    pub south: Led,
    pub west: Led,
}

pub struct Led {
    pin: Pin<Output<PushPull>>,
}

impl Led {
    pub fn on(&mut self) {
        self.pin.set_high();
    }
    
    pub fn off(&mut self) {
        self.pin.set_low();
    }
    
    pub fn toggle(&mut self) {
        self.pin.toggle();
    }
}

impl Leds {
    pub fn new() -> Self {
        let dp = stm32::Peripherals::take().unwrap();
        let gpiod = dp.GPIOD.split();
        
        Leds {
            north: Led::new(gpiod.pd12.into_push_pull_output()),
            east: Led::new(gpiod.pd13.into_push_pull_output()),
            south: Led::new(gpiod.pd14.into_push_pull_output()),
            west: Led::new(gpiod.pd15.into_push_pull_output()),
        }
    }
}
```

### 🔍 BSP Advantages

✅ **Easy to Use**: Simple, intuitive APIs  
✅ **Quick Start**: Minimal configuration required  
✅ **Board Knowledge**: Pin assignments pre-configured  
✅ **Good for Prototyping**: Rapid development  

### ⚠️ BSP Challenges

❌ **Board-Specific**: Not portable to other boards  
❌ **Limited Flexibility**: May not support all configurations  
❌ **Abstraction Hiding**: May obscure important details  
❌ **Maintenance**: Needs updates for board revisions  

---

## Choosing the Right Approach

### 🎯 Decision Matrix

```mermaid
graph TD
    A[Start] --> B{What is your goal?}
    
    B -->|Maximum Performance| C[PAC]
    B -->|General Applications| D[HAL]
    B -->|Rapid Prototyping| E[BSP]
    B -->|Learning Hardware| F[PAC]
    B -->|Production Code| G[HAL]
    B -->|Quick Demo| H[BSP]
    
    C --> I[Direct Register Access]
    D -->J[Trait-Based Abstractions]
    E -->K[Board-Specific Convenience]
    F -->I
    G -->J
    H -->K
    
    style C fill:#FF6B6B
    style D fill:#4ECDC4
    style E fill:#45B7D1
```

### 📊 Comparative Analysis

| **Criterion** | **PAC** | **HAL** | **BSP** |
|--------------|---------|---------|---------|
| **Performance** | Excellent | Very Good | Good |
| **Portability** | None | Good | Poor |
| **Ease of Use** | Poor | Good | Excellent |
| **Control** | Maximum | High | Moderate |
| **Learning** | Steep | Medium | Easy |
| **Debugging** | Direct | Good | Indirect |
| **Community** | Small | Large | Medium |

### 🔄 Hybrid Approaches

Real-world applications often **mix approaches** for optimal results:

```rust
use embedded_hal::digital::v2::OutputPin;
use stm32f4xx_hal::prelude::*;
use stm32f4xx_hal::stm32;

fn advanced_blinky() -> ! {
    let dp = stm32::Peripherals::take().unwrap();
    
    // HAL approach for basic GPIO
    let gpiod = dp.GPIOD.split();
    let mut led = gpiod.pd12.into_push_pull_output();
    
    // PAC approach for fine-grained timing control
    let rcc = dp.RCC;
    rcc.apb1enr.modify(|_, w| w.tim6en().enabled());
    let tim6 = dp.TIM6;
    tim6.psc.write(|w| w.psc().bits(83)); // 1MHz
    tim6.arr.write(|w| w.arr().bits(1000)); // 1kHz
    
    loop {
        led.toggle();
        // PAC timing for precise control
        tim6.cnt.write(|w| w.cnt().bits(0));
        while tim6.sr.read().uif().bit_is_clear() {}
        tim6.sr.modify(|_, w| w.uif().clear());
    }
}
```

### 🎯 Workshop Approach

**For this workshop, we'll focus on HAL** because it provides:
- ✅ **Good balance** of control and usability
- ✅ **Learning foundation** for embedded-hal traits  
- ✅ **Portability** skills for future projects
- ✅ **Industry relevance** - commonly used in production

> **Note**: Understanding PAC is valuable for optimization and debugging  
> **Note**: BSPs are excellent for rapid prototyping  

---

> **🎓 Next**: Building a Blinky application step-by-step using HAL