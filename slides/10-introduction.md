# 🦀 Embedded Rust Workshop - Part 2

---

## Welcome to Embedded Rust! 🚀

### What Makes Embedded Rust Special?

🔥 **Performance**: Zero-cost abstractions, direct hardware control

🛡️ **Memory Safety**: No null pointers, no buffer overflows, guaranteed by compiler

🎯 **Reliability**: Deterministic behavior, predictable timing, no garbage collection

⚡ **Hardware Access**: Direct register access while maintaining safety

### Why Learn Embedded Rust in 2025?

- **Growing adoption**: Automotive, aerospace, IoT devices
- **Industry backing**: Microsoft Azure Sphere, Amazon FreeRTOS
- **Safety-critical applications**: Medical devices, industrial control
- **Better C++ alternative**: Without the undefined behavior

### STM32F407-Discovery Board Overview

```mermaid
graph LR
    subgraph "STM32F407VGT6"
        CPU[Cortex-M4F @ 168MHz]
        FLASH[1MB Flash]
        RAM[192KB RAM]
    end
    
    subgraph "Peripherals"
        LED[4x User LEDs]
        BUTTON[2x User Buttons]
        USB[USB OTG FS/HS]
        ETH[Ethernet]
        AUDIO[Audio Codec]
    end
    
    subgraph "Sensors"
        ACC[LIS3DSH Accelerometer]
        TEMP[Temperature Sensor]
        GYRO[Optional Gyro]
    end
    
    subgraph "Debug"
        STLINK[ST-LINK/V2]
        SWD[SWD Interface]
    end
    
    CPU --> LED
    CPU --> BUTTON
    CPU --> ACC
    STLINK --> SWD
    SWD --> CPU
```

> **"Embedded Rust brings modern programming language features to microcontrollers without sacrificing performance or safety."** - Embedded Rust Team

---

## Workshop Structure & Goals

### 🎯 Learning Objectives

By the end of this 4-hour workshop, you will:

✅ Understand **cross-compilation** and embedded toolchain setup

✅ Master **PAC, HAL, and BSP** approaches for hardware access

✅ Create a **blinky application** using HAL with step-by-step understanding

✅ Implement **PWM control** for variable brightness LEDs

✅ Read **accelerometer data** via SPI interface

✅ Build **3 complete projects**: Breather LED, Leveler, Compass

✅ Use **cargo-embed** and **OpenOCD** for flashing and debugging

### 📊 Workshop Timeline

```mermaid
gantt
    title Embedded Rust Workshop (240 minutes)
    dateFormat HH:mm
    axisFormat %H:%M
    Initial vert : vert, v1, 13:00, 2m
    section Foundations
    Setup & Toolchain     : 15m
    PAC/HAL/BSP           : 30m
    section Core Examples
    Blinky HAL            : 40m
    PWM Example           : 20m 
    Accelerometer         : 30m
    section Projects
    Breather LED          : 20m
    Leveler Project       : 30m
    Compass Project       : 20m
    section Wrap-up
    Summary & Resources    : 20m
    Q&A                   :  20m
```

### 🛠️ Hardware & Software Setup

- **STM32F407-Discovery** board with ST-LINK
- **USB cable** for power and programming
- **Rust toolchain** with embedded target
- **cargo-embed** and **OpenOCD** for flashing
- **VSCode** with embedded extensions

### 🏗️ Learning Approach

**Theory → Code → Hardware → Projects**

1. **📚 Theory**: Embedded concepts and hardware access methods
2. **💻 Code**: Step-by-step implementation details
3. **🔌 Hardware**: Understanding real hardware behavior
4. **🎯 Projects**: Complete functional applications


---

> **🎓 Next**: Understanding the embedded toolchain and cross-compilation