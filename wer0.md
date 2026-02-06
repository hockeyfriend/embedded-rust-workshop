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

# **Embedded Rust Workshop**
## Prof. Dr. Gian Ricardo Berkenbrock
## Prof. Dr. Ulrich Margull

---

## Agenda for this workshop

1. Setup and Tooling
1. Fundamentals
1. ...
1. Wrap-up

---

# Tooling

- Install Rustup: https://rust-lang.org/tools/install/
    - Windows: follow the link in ths button: "Download rustup-init.exe (x64)"
    - Other Option: "Windows Subsystem for Linux"
    - Update toolchain (every ~6w): ```rustup update```

-rustup show
-cargo -V
-rustc -V

---

# vscode extensions:
- rust analyzer
- even better toml
- Error lens
- Crates-io or Dependi

---

# Hardware

STM32F407G-DISC1(1): https://www.st.com/en/evaluation-tools/stm32f4discovery.html
    - Board: um1472-discovery-kit-with-stm32f407vg-mcu-stmicroelectronics.pdf
    - Board details: stm32f4discovery.pdf  (1-Mbyte flash memory and 192-Kbyte RAM)
- STM32F407VGT6 (2) microcontroller (Arm 32-bit Cortex-M4 (3) ([details](https://developer.arm.com/Processors/Cortex-M4)) CPU with FPU): https://www.st.com/en/microcontrollers-microprocessors/stm32f407vg.html
    - Programming manual: pm0214-stm32-cortexm4-mcus-and-mpus-programming-manual-stmicroelectronics.pdf

---

# Cross-compiling

\<arch>\<sub>-\<vendor>-\<sys>-\<env>
- arch = x86_64, i386, arm, ...
- sub = (ex. arm) v5, v6, v7m
- vendor (optional) = pc, apple, ibm
- sys = none, linux, win32, darwin, etc..
- env = eabi, gnu, elf, ...

Platform Support (4): https://doc.rust-lang.org/beta/rustc/platform-support.html
tool for armv7em (5): thumbv7em-none-eabihf - Bare Armv7E-M, hardfloat

---

# Setting up

Adding target to the compiler 
```bash
rustup target add thumbv7em-none-eabihf
rustup show
``` 

---

# New Project

Create: ```cargo new [project name]```

---

# Dependency management
## "Crate" - crates.io

- cortex-m-rt
    - ```cargo add cortex-m-rt```
    - memory.x

```bash
mkdir .cargo
touch .cargo/config.toml
```

[Reference Manual](rm0090-stm32f405415-stm32f407417-stm32f427437-and-stm32f429439-advanced-armbased-32bit-mcus-stmicroelectronics.pdf) (memory map - flash):
<!-- 
  RAM    (xrw)    : ORIGIN = 0x20000000,   LENGTH = 192K
  FLASH    (rx)    : ORIGIN = 0x8000000,   LENGTH = 1024K
 -->
- update rust analyzer to use our target
- ```cargo check``` -> error??

---

#Panic handler

```rust
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
```
- Crate: panic-halt - ```cargo add panic-halt```

Add to the main.rs: ```use panic_halt as _;```

- ```cargo check``` then build it

---

# Tools

```rustup component add llvm-tools```
```cargo install cargo-binutils```
```cargo size -- -Ax```
Flash: 
```cargo install cargo-embed``` then
```curl --proto '=https' --tlsv1.2 -LsSf https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh``` 


<!-- Enabling USB from windows to wsl2 ubuntu
    - UDEV rules (WSL): https://probe.rs/docs/getting-started/probe-setup/
Windows:
    - install usbipd: https://github.com/dorssel/usbipd-win/releases/tag/v5.3.0
    - usbipd list
    - Find STLink device
    - usbipd bind --busid 1-5 // using admin cmd
    - usbipd attach --wsl --busid 1-5
    - usbipd detach --busid 1-5 // to remove usb device
 -->
---

# Debugging RTT - message

- Crate: rtt-target
- Critical section: cortex-m using feature critical-section-single-core
```cargo add cortex-m --features critical-section-single-core```

GDB : ```sudo apt install gdb-multiarch``` and arm Toolchain [here](https://developer.arm.com/downloads/-/arm-gnu-toolchain-downloads)
gdb-multiarch
target remote :1337
load
disassemble
set print asm-demangle on
break main.rs:14
continue
stepi

---


## IDE: Integrated Development Environment Tools and Features

2. Visual Studio Code - https://code.visualstudio.com/
    - IDE full featured if *with extensions*
    - Linux/Windows/Mac

1. Any other
    - Up to you
    - vi, emacs, theia, etc.


---

## Errors

Some comments about compilers:
1. They are your buddy
1. Errors are the default state
1. Don't panic! Read them!
1. Read carefully
1. A search engine/ai assistant can help you
1. Use others sites: StackOverflow (programming forum)
1. Documentation: 
    - [The Rust Book](https://doc.rust-lang.org/book/) - [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - [Rust Reference](https://doc.rust-lang.org/reference/)
1. Blogs