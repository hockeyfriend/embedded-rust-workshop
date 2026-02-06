# Toolchain Setup Verification Exercise

## Learning Objectives
- Install and verify the embedded Rust toolchain
- Configure cross-compilation target
- Set up cargo-embed and OpenOCD
- Validate configuration files

## Prerequisites
- Standard Rust toolchain installed (`rustc`, `cargo`)
- STM32F407-Discovery board
- USB cable
- Administrator/ sudo access (for drivers if needed)

## Instructions

### Step 1: Install Target
Install the ARM Cortex-M4F target:
```bash
rustup target add thumbv7em-none-eabihf
```

### Step 2: Install cargo-embed
Install the cargo-embed tool:
```bash
cargo install cargo-embed
```

### Step 3: Install OpenOCD
Follow platform-specific instructions:
- **Windows**: Download from [OpenOCD official site](https://openocd.org/)
- **macOS**: `brew install openocd`
- **Linux**: `sudo apt install openocd` or `sudo dnf install openocd`

### Step 4: Configure ST-LINK Drivers
- **Windows**: Install ST-Link drivers from ST website
- **macOS/Linux**: Drivers usually included with system
- Verify device appears when connected

### Step 5: Test Compilation
Run the following command:
```bash
cargo check
```

### Step 6: Verify Configuration
Check that these files exist and are properly formatted:
- `.cargo/config.toml`
- `Embed.toml` 
- `openocd.cfg`

## Verification Checklist

- [ ] Target `thumbv7em-none-eabihf` is installed
- [ ] `cargo-embed` command works
- [ ] `openocd --version` shows version
- [ ] Project compiles without errors
- [ ] Configuration files are valid
- [ ] STM32F407-Discovery board is recognized by system

## Troubleshooting

### Target Not Found
```bash
# Fix: Install missing target
rustup target add thumbv7em-none-eabihf
```

### cargo-embed Not Found
```bash
# Fix: Check cargo bin directory in PATH
echo $PATH | grep -i cargo
```

### Permission Issues (Linux/macOS)
```bash
# Fix: Add user to dialout group
sudo usermod -a -G dialout $USER
# Then log out and log back in
```

### Windows Driver Issues
1. Install ST-Link drivers from ST website
2. Check Device Manager for ST-Link device
3. Update drivers if necessary

## Success Criteria

When you can successfully run:
```bash
cargo check
```

And see no compilation errors, your toolchain is ready for embedded development!

## Next Steps

Once verification is complete, you're ready to move to the Blinky HAL exercise.