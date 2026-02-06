# Blinky HAL Exercise

## Learning Objectives
- Configure STM32F407 clocks using HAL
- Set up GPIO pins as outputs
- Implement timer-based delays
- Write a working blinky application

## Prerequisites
- Completed toolchain setup exercise
- STM32F407-Discovery board connected

## Instructions

### Step 1: Understand the Hardware
The STM32F407-Discovery board has 4 user LEDs:
- **LD12 (North)** - Connected to PD12
- **LD13 (East)** - Connected to PD13  
- **LD14 (South)** - Connected to PD14
- **LD15 (West)** - Connected to PD15

In this exercise, we'll make the North LED (LD12) blink.

### Step 2: Read the Code
Open `src/main.rs` and follow the TODO sections:
1. Clock configuration using RCC
2. GPIO configuration for PD12
3. Timer setup for delays
4. Main application loop

### Step 3: Complete the Implementation
Fill in all TODO sections to create a complete blinky application.

### Step 4: Test Your Solution
```bash
cargo check    # Check compilation
cargo build    # Build the binary
```

### Step 5: Flash and Run (Optional)
If you have the board connected:
```bash
cargo embed
```

## Key Concepts

### Clock Configuration
- Use external 8MHz crystal (HSE)
- Configure system clock to 168MHz
- Set appropriate bus clocks (APB1, APB2)

### GPIO Configuration
- Take ownership of GPIOD port
- Configure PD12 as push-pull output
- Use HAL methods for pin configuration

### Timer Delays
- Use Timer2 for delay abstraction
- Create delay object for blocking delays
- Use `delay_ms()` method

### Application Loop
- Toggle LED using `toggle()` method
- Add appropriate delay (500ms recommended)
- Loop forever using `loop { }`

## Expected Behavior

When working correctly:
- The North LED (LD12) should turn on for 500ms
- Then turn off for 500ms  
- Repeat continuously

## Troubleshooting

### Compilation Errors
- Check imports are complete
- Verify method calls match HAL API
- Ensure all peripherals are properly configured

### LED Not Blinking
- Verify correct pin (PD12 for LD12)
- Check clock configuration
- Ensure timer is properly configured

### Timing Issues
- Verify clock frequencies are correct
- Check delay duration is appropriate
- Ensure timer is running at expected speed

## Success Criteria

- [ ] Code compiles without errors
- [ ] All TODO sections are completed
- [ ] LED blinks at ~1Hz rate when flashed
- [ ] Code follows embedded-hal conventions
- [ ] Proper error handling (unwrap usage)

## Extensions (Optional)

1. **Multiple LEDs**: Blink all 4 LEDs in sequence
2. **Variable Rate**: Change blink rate based on counter
3. **Different Patterns**: Implement various LED patterns

## Next Steps

Once you have a working blinky, you're ready for the PWM LED exercise!