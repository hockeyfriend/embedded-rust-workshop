# 🔧 Topic 1: Embedded Toolchain Setup

---

## Cross-Compilation Fundamentals

### 🎯 What is Cross-Compilation?

Cross-compilation is **building code on one architecture** to run on **another architecture**.

```mermaid
graph LR
    subgraph "Development Machine"
        HOST[x86_64 Windows/Linux/Mac]
        RUSTC[rustc --target thumbv7em-none-eabihf]
    end
    
    subgraph "Target Device"
        MCU[ARM Cortex-M4F]
        FLASH[Flash Memory]
        EXECUTE[Execution]
    end
    
    HOST --> RUSTC
    RUSTC --> FLASH
    FLASH --> EXECUTE
    
    style HOST fill:#FFB6C1
    style MCU fill:#98FB98
```

### 📚 Target Triple Explanation

**`thumbv7em-none-eabihf`** breaks down as:

| **Component** | **Value** | **Meaning** |
|---------------|-----------|-------------|
| **Architecture** | `thumbv7em` | ARM Thumb-2 with DSP extensions (Cortex-M4F) |
| **Vendor** | `none` | No specific vendor |
| **OS** | `none` | Bare metal, no operating system |
| **Environment** | `eabihf` | EABI, hard-float floating point |

### 🔄 Development Flow

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant Rust as Rust Compiler
    participant LL as Linker
    participant Obj as Object File
    participant Flash as STM32 Flash
    
    Dev->>Rust: cargo build
    Rust->>LL: Link libraries
    LL->>Obj: Create ELF binary
    Obj->>Flash: cargo embed flash
    Note over Dev,Flash: Code runs on hardware
```

### 🚀 Why Cross-Compile?

✅ **Performance**: Optimized for target architecture  
✅ **Size**: Smaller binaries, no runtime overhead  
✅ **Control**: Direct hardware access, no OS abstraction  
✅ **Real-time**: Deterministic execution timing  

---

## Toolchain Components

### 🛠️ Essential Tools

#### 1. **Rustup Target Installation**
```bash
rustup target add thumbv7em-none-eabihf
```

#### 2. **cargo-embed**
```bash
cargo install cargo-embed
```
- Flashes compiled binary to microcontroller
- Provides RTT logging and debug capabilities
- Integrates with probe-rs for hardware access

#### 3. **OpenOCD**
```bash
# Windows: Download from OpenOCD website
# Mac: brew install openocd  
# Linux: apt install openocd
```
- Hardware debugging interface
- Works with ST-LINK debugger
- Supports GDB remote debugging

### 📋 Component Responsibilities

```mermaid
graph TD
    A[Rust Source Code] --> B[cargo build]
    B --> C[LLVM Backend]
    C --> D[Object Files]
    D --> E[Linker]
    E --> F[ELF Binary]
    
    F --> G[cargo-embed]
    G --> H[probe-rs]
    H --> I[ST-LINK Hardware]
    I --> J[STM32 Flash Memory]
    
    K[RTT Logs] --> L[cargo-embed]
    L --> M[Serial Terminal]
    
    style G fill:#98FB98
    style H fill:#98FB98
    style I fill:#98FB98
```

### ⚡ Performance Comparison

| **Compilation Mode** | **Build Time** | **Binary Size** | **Debug Info** |
|---------------------|----------------|-----------------|----------------|
| **Debug** | Fast | Large | Full |
| **Release** | Slow | Small | Optimized |
| **Dev** | Medium | Medium | Essential |

---

## Configuration Files Deep Dive

### 📁 .cargo/config.toml

```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F407VGTx"

[env]
DEFMT_LOG = "debug"
```

**Breaking it down:**
- **`[build] target`**: Default target for all builds
- **`[target] runner`**: Command to flash and run binary
- **`[env]`**: Environment variables for logging

### 🔌 Embed.toml Configuration

```toml
[default.general]
chip = "STM32F407VGTx"

[default.rtt]
enabled = true
show_timestamps = true
log_format = "Defmt"

[default.gdb]
enabled = false

[default.probe]
protocol = "swd"
```

**Key sections:**
- **`[default.general]`**: Target chip specification
- **`[default.rtt]`**: Real-Time Transfer logging setup
- **`[default.gdb]`**: GDB debugging configuration
- **`[default.probe]`**: Debug protocol (SWD vs JTAG)

### 🔧 OpenOCD Configuration

```cfg
source [find interface/stlink.cfg]
source [find target/stm32f4x.cfg]

reset_config srst_only srst_nogate
adapter speed 2000
transport select swd
```

**Configuration details:**
- **`interface`**: Debug probe hardware
- **`target`**: Specific microcontroller family
- **`reset_config`**: Hardware reset behavior
- **`adapter speed`**: SWD communication speed

---

## Project Structure for Embedded Projects

### 📁 Standard Embedded Project Layout

```mermaid
graph TD
    A[Project Root] --> B[Cargo.toml]
    A --> C[src/]
    A --> D[.cargo/]
    A --> E[Embed.toml]
    A --> F[build.rs]
    
    B --> G[[dependencies]]
    B --> H[edition = "2021"]
    B --> I[crate-type = ["rlib"]]
    
    C --> J[main.rs]
    C --> K[lib.rs]
    C --> L[interrupts.rs]
    
    D --> M[config.toml]
    
    style B fill:#98FB98
    style C fill:#FFB6C1
    style D fill:#FFE4B5
```

### 📝 Essential Cargo.toml

```toml
[package]
name = "embedded-project"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = "0.7"
cortex-m-rt = "0.7"
embedded-hal = "0.2.7"
panic-halt = "0.2"
nb = "1.0"
stm32f4xx-hal = { version = "0.17", features = ["stm32f407", "rt"] }

[[bin]]
name = "embedded-project"
path = "src/main.rs"
```

### 🎯 Key Dependencies Explained

| **Crate** | **Purpose** | **Key Features** |
|-----------|-------------|------------------|
| **cortex-m** | Cortex-M utilities | Interrupt handling, register access |
| **cortex-m-rt** | Runtime support | Entry point, vector table |
| **embedded-hal** | Hardware abstractions | Trait definitions for peripherals |
| **panic-halt** | Panic handler | Simple halt on panic |
| **stm32f4xx-hal** | Device HAL | Peripheral implementations |
| **nb** | Non-blocking I/O | Try/catch for embedded operations |

### 🔥 Entry Point Pattern

```rust
#![no_std]  // Don't link the Rust standard library
#![no_main] // Don't use the main entry point

use cortex_m_rt::entry;

#[entry]
fn main() -> ! {
    // Your embedded code here
    loop {
        // Main application loop
    }
}
```

---

## Setup Verification Exercise

### 🎯 Exercise: Toolchain Setup Verification

**Navigate to:** 📁 [exercises/01-toolchain-setup](../../exercises/01-toolchain-setup/)

#### ✅ Checklist Items

1. **[ ] Target Installation**
   ```bash
   rustup target list --installed | grep thumbv7em-none-eabihf
   ```

2. **[ ] cargo-embed Installation**
   ```bash
   cargo install --list | grep cargo-embed
   ```

3. **[ ] OpenOCD Installation**
   ```bash
   openocd --version
   ```

4. **[ ] Project Compilation**
   ```bash
   cd exercises/01-toolchain-setup
   cargo check
   ```

5. **[ ] Configuration Validation**
   - Verify `.cargo/config.toml` target setting
   - Check `Embed.toml` chip configuration
   - Validate `openocd.cfg` interface

#### 🔍 Troubleshooting Common Issues

| **Issue** | **Symptom** | **Solution** |
|-----------|-------------|--------------|
| **Target not found** | `error: couldn't find target` | Install with `rustup target add` |
| **Permission denied** | USB access errors | Install ST-LINK drivers |
| **Binary not found** | `cargo-embed: command not found` | Add to PATH or reinstall |
| **Configuration error** | Invalid chip name | Verify STM32F407VGTx spelling |

#### 📋 Validation Steps

```mermaid
graph LR
    A[Start] --> B[Install Target]
    B --> C[Install cargo-embed]
    C --> D[Setup OpenOCD]
    D --> E[Copy Config Files]
    E --> F[Test Compilation]
    F --> G{Success?}
    G -->|Yes| H[Ready for Workshop!]
    G -->|No| I[Troubleshoot]
    I --> F
```

#### 🎉 Success Criteria

✅ All commands execute without errors  
✅ Project compiles successfully  
✅ Configuration files are valid  
✅ Ready for embedded development  

---

> **🎓 Next**: Understanding PAC, HAL, and BSP approaches for hardware access