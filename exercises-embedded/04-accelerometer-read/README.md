# Accelerometer Reading Exercise

## Learning Objectives
- Configure SPI communication for sensor interfacing
- Read LIS3DSH accelerometer registers
- Convert raw sensor data to physical units
- Implement proper timing and error handling

## Prerequisites
- Completed PWM LED exercise
- Understanding of SPI communication protocol
- STM32F407-Discovery board with LIS3DSH sensor

## Hardware Connection

The STM32F407-Discovery board has the LIS3DSH accelerometer already connected:

| **Sensor Pin** | **STM32 Pin** | **Function** |
|---------------|---------------|--------------|
| **CS** | PE3 | Chip Select (but we'll use PA4 for manual control) |
| **SCLK** | PA5 | Serial Clock |
| **MISO** | PA6 | Master In Slave Out |
| **MOSI** | PA7 | Master Out Slave In |

Note: The board has dedicated connections, but we'll configure our own SPI1 pins for learning purposes.

## Instructions

### Step 1: Understand LIS3DSH Communication
The LIS3DSH communicates via SPI with these key features:
- **8-bit addresses** with read/write bit (MSB)
- **16-bit data** for acceleration values (high + low bytes)
- **Multi-byte reads** supported (sequential register reading)
- **1MHz maximum SPI clock** recommended

### Step 2: Register Map Overview
Key LIS3DSH registers:
- **0x0F**: WHO_AM_I - Should return 0x3F
- **0x20**: CTRL_REG4 - Output data rate configuration
- **0x24**: CTRL_REG6 - Full scale range (±2g/±4g/±8g/±16g)
- **0x28-0x2D**: OUT_X/Y/Z_L/H - Acceleration data registers

### Step 3: Complete the Implementation
Open `src/main.rs` and complete the TODO sections:
1. Configure SPI1 with correct pins and parameters
2. Implement register read/write functions
3. Initialize the LIS3DSH sensor
4. Read acceleration data from X/Y/Z axes
5. Convert raw 16-bit data to g units
6. Add basic data processing or output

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

### SPI Configuration for LIS3DSH
- **Clock Polarity (CPOL)**: 0 (idle low)
- **Clock Phase (CPHA)**: 1 (capture on second edge)
- **Data Order**: MSB first
- **Clock Speed**: 1MHz (safe for most conditions)

### Register Reading Process
1. Pull CS low to start transaction
2. Send register address with read bit set (MSB = 1)
3. Read data from sensor
4. Pull CS high to end transaction

### Register Writing Process
1. Pull CS low to start transaction
2. Send register address with write bit clear (MSB = 0)
3. Send data to write
4. Pull CS high to end transaction

### Data Conversion
- Raw data is 16-bit signed integer
- Conversion factor depends on range setting:
  - ±2g: 0.001g per LSB
  - ±4g: 0.002g per LSB
  - ±8g: 0.004g per LSB
  - ±16g: 0.012g per LSB

## Expected Behavior

When working correctly:
- Device ID register should return 0x3F
- Acceleration data should be readable from all three axes
- At rest, Z-axis should read ~1.0g (gravity)
- X and Y axes should read ~0.0g when level
- Data should update continuously at configured rate

## Troubleshooting

### SPI Communication Issues
- Verify pin configuration (alternate functions)
- Check clock polarity and phase settings
- Ensure chip select is correctly controlled
- Verify SPI clock speed is appropriate

### Device ID Issues
- Check register address (should be 0x0F)
- Verify read bit is set in address (0x80 | address)
- Ensure CS pin transitions correctly
- Check SPI connections

### Data Reading Issues
- Verify axis register addresses (X: 0x28, Y: 0x2A, Z: 0x2C)
- Check that you're reading both high and low bytes
- Ensure proper 16-bit integer assembly
- Verify sensor is properly initialized

### Conversion Issues
- Check range configuration in CTRL_REG6
- Verify correct scale factor for range
- Ensure proper type conversion (i16 to f32)
- Check for integer overflow issues

## Success Criteria

- [ ] Code compiles without errors
- [ ] SPI1 is configured with correct pins and parameters
- [ ] Device ID verification passes (returns 0x3F)
- [ ] Acceleration data is readable from all axes
- [ ] Raw data is properly converted to g units
- [ ] Sensor initialization is successful
- [ ] Continuous data reading works

## Extensions (Optional)

1. **Data Filtering**: Implement moving average filter
2. **Orientation Detection**: Determine board orientation from acceleration
3. **Motion Detection**: Detect shake or tap events
4. **Data Logging**: Store acceleration samples for analysis
5. **Threshold Detection**: Trigger actions when acceleration exceeds limits

## Technical Notes

### Timing Considerations
- Maximum SPI clock: 10MHz (use 1MHz for reliability)
- Minimum CS high time between transactions: 50ns
- Register write latency: ~10µs
- Data ready time: depends on configured ODR

### Error Handling
- SPI transfer failures: retry or reset
- Invalid device ID: sensor not connected or faulty
- Data overflow: sensor range exceeded
- Communication timeout: check wiring

### Performance Optimization
- Use DMA for high-speed data transfer
- Implement FIFO reading for continuous streaming
- Minimize register read operations
- Use interrupts for data ready signaling

## Next Steps

Once you can successfully read accelerometer data, you're ready for the first project: Breather LED!