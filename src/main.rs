#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};

use atsamd_hal::{
    clock::GenericClockController,
    fugit::RateExtU32,
    gpio::Pins,
    pac::Peripherals,
    sercom::{Sercom2, i2c},
};

const AS5600_ADDRESS: u8 = 0x36;

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("SAMD21 started");

    let mut peripherals = Peripherals::take().unwrap();

    // Configure the main clock at 48 MHz.
    let mut clocks = GenericClockController::with_internal_32kosc(
        peripherals.gclk,
        &mut peripherals.pm,
        &mut peripherals.sysctrl,
        &mut peripherals.nvmctrl,
    );

    // Configure SERCOM2's generic clock.
    let gclk0 = clocks.gclk0();
    let _sercom2_clock = clocks.sercom2_core(&gclk0);

    // Configure GPIO.
    let pins = Pins::new(peripherals.port);

    // PA12 = SDA, PA13 = SCL.
    let pads = i2c::Pads::<Sercom2, _, _>::new(pins.pa12, pins.pa13);

    // Initialise I2C at 100 kHz.
    let mut i2c = i2c::Config::new(&peripherals.pm, peripherals.sercom2, pads, 48.MHz())
        .baud(100.kHz())
        .enable();

    loop {
        let mut status = [0u8; 1];
        let mut data = [0u8; 2];
        let mut magnetic = [0u8; 3];

        let status_result =
            embedded_hal::i2c::I2c::write_read(&mut i2c, AS5600_ADDRESS, &[0x0B], &mut status);

        let angle_result =
            embedded_hal::i2c::I2c::write_read(&mut i2c, AS5600_ADDRESS, &[0x0C], &mut data);

        let agc_angle_result =
            embedded_hal::i2c::I2c::write_read(&mut i2c, AS5600_ADDRESS, &[0x1A], &mut magnetic);

        if status_result.is_ok() && angle_result.is_ok() && agc_angle_result.is_ok() {
            let angle = (u16::from(data[0] & 0x0F) << 8) | u16::from(data[1]);
            let agc = magnetic[0];
            let magnitude = (u16::from(magnetic[1]) << 8) | u16::from(magnetic[2]);

            rprintln!(
                "MD (mag det): {}  ML (too weak): {}  MH (too strong): {}  AGC: {}  Angle: {}  Magnitude: {}",
                status[0] & 0x20 != 0,
                status[0] & 0x10 != 0,
                status[0] & 0x08 != 0,
                agc,
                angle,
                magnitude,
            );
        }

        // Approximately 0.5 s at 48 MHz.
        cortex_m::asm::delay(6_000_000);
    }
}
