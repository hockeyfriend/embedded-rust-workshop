# PWM LED Control Exercise

## Learning Objectives
- Configure STM32F407 timers for PWM generation
- Set up GPIO pins for PWM output
- Control LED brightness with duty cycle
- Implement smooth fading effects

## Prerequisites
- Completed Blinky HAL exercise
- Understanding of GPIO and timer concepts
- STM32F407-Discovery board

## Instructions

### Step 1: Understand PWM Hardware
The STM32F407 has multiple timers that can generate PWM signals:
- **TIM4**: Used in this exercise (PB6 = TIM4_CH1)
- **TIM2, TIM3, TIM5**: Also available for PWM
- Each timer can generate multiple independent PWM channels

### Step 2: PWM Configuration Process
1. **Enable Timer Clock**: Configure RCC to enable timer
2. **Configure GPIO**: Set pin for alternate function (PWM)
3. **Setup Timer**: Configure frequency and resolution
4. **Enable PWM**: Start PWM generation
5. **Control Duty**: Adjust brightness dynamically

### Step 3: Complete the Implementation
Open `src/main.rs` and complete the TODO sections:
1. Configure system clocks
2. Set up GPIO for PWM output
3. Configure Timer4 for 1kHz PWM
4. Implement brightness control logic
5. Create smooth fading effects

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

### PWM Frequency Selection
- **Too low** (< 100Hz): Visible flicker
- **Good range** (1-10kHz): Smooth dimming, good efficiency
- **Too high** (> 100kHz): Reduced efficiency, EMI issues

### Duty Cycle Control
- **0%**: LED completely off
- **50%**: LED at medium brightness
- **100%**: LED at full brightness
- **Intermediate values**: Variable brightness

### Timer Configuration
- **Prescaler**: Divides input clock frequency
- **Auto-reload**: Sets PWM frequency
- **Capture/Compare**: Sets duty cycle

### GPIO Alternate Functions
- PWM pins must be configured for alternate function mode
- Each pin can be routed to different peripherals
- Check datasheet for pin-to-peripheral mapping

## Expected Behavior

When working correctly:
- LED should smoothly fade from dark to full brightness
- Then fade back down in a smooth breathing pattern
- No visible flicker during dimming
- Repeat cycle continuously

## Troubleshooting

### PWM Not Working
- Verify GPIO alternate function configuration
- Check timer clock enable
- Ensure PWM is enabled (enable() method)

### Inconsistent Brightness
- Check PWM frequency (too low may cause flicker)
- Verify duty cycle calculation
- Ensure timer is running at correct speed

### Compilation Errors
- Check imports for PWM types
- Verify generic parameters match hardware
- Ensure all method calls are correct

## Success Criteria

- [ ] Code compiles without errors
- [ ] PWM is configured on correct pin (PB6)
- [ ] PWM frequency is appropriate (1kHz recommended)
- [ ] Brightness control works smoothly
- [ ] Fading effects are implemented
- [ ] No visible flicker in output

## Extensions (Optional)

1. **Multiple LEDs**: Use multiple PWM channels
2. **Variable Rate**: Change fading speed dynamically
3. **Patterns**: Create different lighting patterns
4. **User Input**: Control brightness with button

## Technical Notes

### Pin Configuration
- **PB6**: TIM4 Channel 1 - Use for this exercise
- **PB7**: TIM4 Channel 2 - Available for additional PWM
- **PB8**: TIM4 Channel 3 - Available for additional PWM
- **PB9**: TIM4 Channel 4 - Available for additional PWM

### Timer Clock Calculation
```
System Clock: 168MHz
APB1 Timer Clock: 84MHz
Desired PWM Frequency: 1kHz
Period Value: 84,000,000 / 1,000 = 84,000
```

### Duty Cycle Range
- 0 to get_max_duty() value
- For 1kHz PWM: 0 to 83,999
- Can be scaled to percentage (0-100) for easier control

## Next Steps

Once you have working PWM control, you're ready for the accelerometer reading exercise!