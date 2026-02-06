---
marp: true
theme: plato
size: 16:9
paginate: true/
##headingDivider: 2
class: 
  - lead 
##  - invert
backgroundImage: url('bg-thi.jpg')
transition: slide
---
<style>   
   li:hover {
      background-color: rgba(5, 113, 255, 0.829);
   }
  .sizeBIG {
    font-size: 35pt;
  }
</style>

# Embedded Rust Workshop 
## Embedded Systems Laboratory - THI
## Prof. Dr. Gian Ricardo Berkenbrock
## Prof. Dr. Ulrich Margull

---

## Overview

This workshop is a quick overview to Rust fundamentals and embedded for intermediate programmers. 
The workshop covers ownership, borrowing, pattern matching, enums, error handling, structs, traits, and Cargo basics, HAL .



## Prerequisites

- Intermediate programming experience (familiar with variables, functions, loops from other languages)
- Rust toolchain installed (`rustup`, `cargo`, `rustc`)
- VSCode with recommended extensions (see `.vscode/extensions.json`)

---

### VSCode Extensions (Pre-configured)
```json
{
    "recommendations": [
        "rust-lang.rust-analyzer",
        "vadimcn.vscode-lldb",
        "tamasfe.even-better-toml",
        "usernamehw.errorlens",
        "hdevalke.rust-test-lens",
        "ms-vscode.hexeditor",
        "BarbossHack.crates-io",
        "cschlosser.doxdocgen",
        "ark120202.cargo",
        "fill-labs.dependi" 
    ]
}
```

---

## Setup Instructions

1. **Clone or extract this workshop repository**
2. **Open in VSCode** - The workspace is already configured with:
   - Rust Analyzer for intelligent code completion
   - Recommended extensions will be prompted for installation
   - Pre-configured Cargo tasks (check, build, run, test, clippy, fmt)
   - Proper formatting and linting settings

3. **Verify installation**: Open terminal in VSCode and run:
   ```bash
   cargo --version
   rustc --version
   ```

---

## 🛠️ Hardware Requirements

### Required Equipment
- **STM32F407-Discovery** development board
- **Micro-USB cable** for power and programming
- **Computer** with Rust toolchain installed

### Board Features Used
- **Cortex-M4F** microcontroller @ 168MHz
- **4x User LEDs** (PD12-PD15) for visual feedback
- **LIS3DSH** 3-axis accelerometer with SPI interface
- **ST-LINK/V2** debugger for flashing

---

## 📋 Prerequisites

### Software Requirements
- **Rust toolchain** (rustup, cargo, rustc)
- **Thumb target**: `rustup target add thumbv7em-none-eabihf`
- **cargo-embed**: `cargo install cargo-embed`
- **OpenOCD and Probe RS**: Platform-specific installation
- **VSCode** with embedded extensions

### Knowledge Requirements
- Basic understanding of **electronics** and **microcontrollers**
- Familiarity with **GPIO**, **SPI**, and **I2C** concepts

---

## Workshop Structure

### Topics:
- **Setup & Introduction**
- **Fundamentals**: 
    1. Ownership: move semantics, memory safety 
    2. Borrowing: references, lifetimes 
    3. Pattern Matching: match expressions, destructuring 
    4. Enums: enum variants, Option/Result 
    5. Error Handling: option, Result, custom errors 
    6. Structs: struct types, methods 
    7. Traits: trait definitions, implementations 
    8. Cargo Basics: workspaces, dependencies 

---
## Workshop Structure (2)
### Topics:
- **Embedded Rust**
    1. Toolchain Changes
    1. PAC/HAL/BSP Approaches
    1. Blinky (HAL step-by-step)
    1. PWM and Accelerometer Example
    1. Projects
- **Wrap-up & Good bye**

---

## 📁 Directory Structure

```
workshop/
├── slides/                    # presentations
├── exercises/                 # hands-on exercises
├── demos/                     # demonstration projects
├── solutions/                 # Complete reference solutions
├── openocd.cfg               # OpenOCD hardware configuration
├── Cargo.toml                # Workspace configuration
└── README.md                 # This file
```

---

## How to Use This Workshop

### For Students

1. **Navigate to the exercise directory**: `cd exercises/01-ownership`
2. **Read the README.md** in each exercise folder for specific instructions
3. **Open `src/main.rs`** and complete the TODO sections
4. **Test your solution**: `cargo test`
5. **Run your code**: `cargo run`
6. **Check formatting**: `cargo fmt`
7. **Lint your code**: `cargo clippy`

---


## VSCode Features

### Pre-configured Tasks

Use `Ctrl+Shift+P` (or `Cmd+Shift+P` on Mac) and type "Tasks: Run Task" to access:
- `cargo check` - Quick compilation check
- `cargo build` - Build the project
- `cargo run` - Run the current project
- `cargo test` - Run tests
- `cargo clippy` - Run linter
- `cargo fmt` - Format code

---

### Keyboard Shortcuts

- `F5` - Debug the current project (requires CodeLLDB)
- `Ctrl+Shift+B` - Build the project
- `Ctrl+P` - Quick file navigation
- `Ctrl+Shift+O` - Go to symbol in file

---

### Code Intelligence

- **Inlay hints** show types and lifetimes
- **Error squiggles** provide immediate feedback
- **Auto-completion** suggests valid code completions
- **Go to definition** (`F12`) for navigation
- **Find references** (`Shift+F12`) to see usage

---

## Common Workshop Issues

### Rust Toolchain Issues
```bash
# Update Rust toolchain
rustup update

# Install required components
rustup component add rustfmt
rustup component add clippy
```

---

### Extension Issues
If rust-analyzer isn't working:
1. Check the output panel for rust-analyzer diagnostics
2. Restart rust-analyzer: `Ctrl+Shift+P` → "rust-analyzer: Restart server"
3. Ensure the project has a `Cargo.toml` file

---

### Build Issues
- **Multiple binaries**: Use `cargo run --bin <binary_name>`
- **Workspace issues**: Run `cargo check --workspace` from root
- **Dependency issues**: Run `cargo build --workspace` to resolve

---

## Learning Path

### Foundational Concepts
1. **Memory Safety**: Understanding how Rust prevents common bugs
2. **Zero-cost Abstractions**: Learning how Rust achieves performance
3. **Type System**: Mastering Rust's strong typing

---

### Progressive Complexity
- Start with **ownership** (fundamental)
- Move to **borrowing** (references to owned data)
- Progress to **pattern matching** (control flow)
- Explore **enums** (custom data types)
- Master **error handling** (robust programs)
- Build **structs** (data structures)
- Implement **traits** (shared behavior)
- Understand **Cargo** (ecosystem tooling)

---

## Assessment
### Self-Assessment
Each exercise includes tests that verify understanding. Students should:
- Complete all TODO sections
- Pass all tests (`cargo test`)
- Ensure code compiles without warnings (`cargo clippy`)
- Format code properly (`cargo fmt`)

---

## Resources
### Documentation
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Reference](https://doc.rust-lang.org/reference/)

### VSCode + Rust
- [rust-analyzer manual](https://rust-analyzer.github.io/manual.html)

### Practice
- [Rustlings](https://github.com/rust-lang/rustlings)

---

## Troubleshooting

### Compilation Errors
1. **Read the error message carefully** - Rust provides excellent diagnostics
2. **Check ownership rules** - Most beginner errors are ownership-related
3. **Review the exercise README** - Each exercise has specific guidance

### Performance Issues
1. **Disable unnecessary extensions** in VSCode
2. **Increase rust-analyzer memory** in settings if needed
3. **Use cargo check** instead of cargo build for faster feedback

---

### Getting Help
- Use the `rust-analyzer: Show hover` feature for inline documentation
- Check the Rust Book for concept explanations
- Ask the instructor for clarification on workshop-specific questions

---

## Conclusion

Rust's learning curve is steep, but the payoff in terms of code safety and performance is significant. 
Take your time with each concept, and don't hesitate to experiment beyond the exercises!

Happy coding! 🦀