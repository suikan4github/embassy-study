#![no_std]
#![no_main]

// Package providing functionality to start tasks.
use embassy_executor::Spawner;
// Package for GPIO control.
use embassy_rp::gpio::{Level, Output};
// Package for timer functionality.
use embassy_time::Timer;
// Link implicitly used packages.
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Peripheral variable for the microcontroller.
    let p = embassy_rp::init(Default::default());
    // PIN_25 corresponds to the on-board LED of the Raspberry Pi Pico.
    // Where PIN_25 is the GPIO bit number, not the physical pin name.
    let mut led = Output::new(p.PIN_25, Level::Low);

    loop {
        // LED of the Raspberry Pi Pico is active-high.
        led.set_high();
        // Keep the LED on for 500 milliseconds.
        Timer::after_millis(500).await;

        led.set_low();
        // Keep the LED off for 500 milliseconds.
        Timer::after_millis(500).await;
    }
}
