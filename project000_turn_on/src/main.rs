#![no_std]
#![no_main]

// Package providing functionality to start tasks.
use embassy_executor::Spawner;
// Package for GPIO control.
use embassy_rp::gpio::{Level, Output};
// Link implicitly used packages.
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Peripheral variable for the microcontroller.
    let p = embassy_rp::init(Default::default());
    // PIN_25 corresponds to the on-board LED of the Raspberry Pi Pico.
    // Where PIN_25 is the GPIO bit number, not the physical pin name.
    let mut led = Output::new(p.PIN_25, Level::Low);

    // LED of the Raspberry Pi Pico is active-high.
    led.set_high();

    // Without this line, LED output pin will be reset 
    // when the main task ends.
    core::future::pending::<()>().await;
}
