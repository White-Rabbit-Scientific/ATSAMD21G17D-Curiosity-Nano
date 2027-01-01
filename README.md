# ATSAMD21G17D Curiosity Nano + AS5600

Rust firmware running on the **Microchip SAM D21 Curiosity Nano (DM320119)** evaluation board, communicating with an **AS5600 magnetic rotary angle sensor** over I²C.

## Getting started

### Requirements

- Microchip SAM D21 Curiosity Nano evaluation board.
- USB cable with a Micro-USB connector for the evaluation board.
- Rust toolchain and the `thumbv6m-none-eabi` compilation target.
- `probe-rs` for programming and debugging via the onboard nEDBG debugger.

### Build and flash

Install the Rust compilation target:

```bash
rustup target add thumbv6m-none-eabi
```

Build the firmware:

```bash
cargo build
```

Flash and run:

```bash
cargo run
```

The project is configured to use `probe-rs` to program the SAMD21 via the onboard debugger. No separate bootloader is required.

## Hardware connections

Connect the Curiosity Nano to the AS5600 as follows:

| SAMD21 Curiosity Nano | AS5600 |
|---|---|
| VTG (pin 51, 3.3 V) | VCC |
| GND (pin 52) | GND |
| PA12 (pin 9, SERCOM2) | SDA |
| PA13 (pin 10, SERCOM2) | SCL |
| GND or VCC | DIR |

**Important:** Do not leave the AS5600 DIR input floating. An undefined logic level can cause unreliable operation and unstable angle readings. Tie DIR to GND for the default direction, or to VCC for the opposite direction.

The GPO pin can be left unconnected if it is not being used.

### Supply voltage

The Curiosity Nano provides a target voltage (VTG) for the connected device. Check that this measures approximately **3.3 V** before connecting the AS5600.

The target voltage is configurable through the Microchip programming/debugging tools, with a range of approximately 1.7–3.6 V. The factory default is 3.3 V, and the setting persists across power cycles.

See the Curiosity Nano User Guide, section 3.3.1.

## Magnet positioning

The supplied magnet in the AS5600 kit (AliExpress) is approximately 3 mm in diameter.

When positioned underneath the PCB, the magnetic field was too weak for reliable operation. Positioning the magnet directly above the AS5600 sensor IC produced much better results.

The AS5600 provides magnetic field diagnostics through its status, AGC and magnitude registers. These are useful for checking magnet alignment and field strength:

- **MD:** Magnet detected.
- **ML:** Magnetic field too weak.
- **MH:** Magnetic field too strong.
- **AGC:** Automatic gain control value.
- **Magnitude:** Measured magnetic field strength.

For reliable operation, both ML and MH should be false.
