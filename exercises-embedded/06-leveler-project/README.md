# Digital Leveler Project

## Project Overview
Create a digital leveler that uses the accelerometer to detect board tilt and displays the direction and magnitude using the 4 LEDs on the STM32F407-Discovery board.

## Learning Objectives
- Calculate tilt angles from accelerometer data
- Implement LED mapping for directional indication
- Apply filtering for stable operation
- Create proportional intensity control

## LED Layout
- **North LED (PD12)**: Forward tilt (pitch positive)
- **East LED (PD13)**: Right tilt (roll positive)  
- **South LED (PD14)**: Backward tilt (pitch negative)
- **West LED (PD15)**: Left tilt (roll negative)

## Instructions
Complete the TODO sections in `src/main.rs` to implement:
1. Configure all 4 PWM channels for LED control
2. Implement tilt angle calculation from accelerometer data
3. Create LED brightness mapping based on tilt magnitude
4. Add filtering for stable operation
5. Test direction detection

## Expected Behavior
- LEDs turn on proportionally to tilt amount in respective directions
- No LEDs active when board is level (within dead zone)
- Smooth transitions as board is tilted
- Stable indication without flickering

## Success Criteria
- [ ] All 4 PWM channels configured correctly
- [ ] Tilt angle calculation working properly
- [ ] LED direction mapping accurate
- [ ] Intensity proportional to tilt magnitude
- [ ] Filtering provides stable operation
- [ ] Dead zone prevents false triggers