# ATSAMD21G17D-Curiosity-Nano + AS5600 angle sensor

Rust code running on Microchip Curiosity Nano Eval board. Comms with AS5600 is I2C. 

## Getting it working
```
rustup target add thumbv6m-none-eabi # cross-compile toolchain
cargo install cargo-hf2 # bootloader
cargo build
cargo run # transfer to microcontroller and run
```

A USB cable with USB-micro connector is required for the eval board end. 

## Connecting the microcontroller board to the AS5600 I2C angle sensor:
```
SAMD21                             AS5600   
3.3 V  (pin 51, labeled "VTG")       VCC       
GND    (pin 52)                      GND       
PA12  (pin 9, SERCOM 2)              SDA       
PA13 (pin 10, SERCOM 2)              SCL        
Tie low or high*                     DIR        

If DIR is left floating, reading can be eroneous. No warning are given in the datasheet.

The "target voltage" generated on the microcontroller should be checked for 3.3V. This voltage can be dynamically changed in Atmel Studio (between 1.7-3.6 V) and persistent through power cycles. 3.3 V is the factory default (See User Guide, 3.3.1).

The supplied magnet (AliExpress AS5600 kit) is about 3 mm diameter and too weak when sitting on the bottom of the PCB. It works when sitting on top of the sensor IC.
