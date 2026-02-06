# Accelerometer Compass Project

## Project Overview
Create a digital compass that uses the accelerometer's X/Y axes to determine direction when the board is tilted on its edge, displaying the 8 compass directions using the 4 LEDs.

## Learning Objectives
- Calculate compass direction from X/Y acceleration
- Implement multi-LED mapping for diagonal directions
- Create smooth direction transitions
- Add stability filtering for reliable operation

## Compass Direction Mapping
- **North LED (PD12)**: Y > 0, |X| < |Y|
- **East LED (PD13)**: X > 0, |X| > |Y|
- **South LED (PD14)**: Y < 0, |X| < |Y|
- **West LED (PD15)**: X < 0, |X| > |Y|
- **Diagonals**: Two LEDs at 80% intensity

## Instructions
Complete the TODO sections in `src/main.rs` to implement:
1. Direction calculation from accelerometer X/Y data
2. LED mapping for 8 compass directions
3. Diagonal direction support (multiple LEDs)
4. Tilt detection (board must be tilted on edge)
5. Filtering for stable operation

## Expected Behavior
- Single LED lights for cardinal directions (N, E, S, W)
- Two LEDs light for diagonal directions (NE, SE, SW, NW)
- No LEDs when board is flat on table
- Smooth transitions between directions
- Accurate direction indication when tilted

## Success Criteria
- [ ] Direction calculation working correctly
- [ ] All 8 directions properly mapped
- [ ] Diagonal directions show two LEDs
- [ ] Tilt detection prevents false readings
- [ ] Filtering provides stable operation
- [ ] Smooth transitions between directions