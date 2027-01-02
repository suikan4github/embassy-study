#![no_std]
#![no_main]

// Package providing functionality to start tasks.
use embassy_executor::Spawner;
// Package for GPIO control and peripheral access.
use embassy_rp::{Peripherals, gpio::{Level, Output}};
// Package for timer functionality.
use embassy_time::Timer;
// Link implicitly used packages.
use {defmt_rtt as _, panic_probe as _};

// Task that repeatedly toggles the LED.
#[embassy_executor::task]
async fn blinker(mut led: Output<'static>, on_period: u64, off_period: u64) {
    loop {
        // LED of the Raspberry Pi Pico is active-high.
        led.set_high();
        // Keep the LED on for the requested period.
        Timer::after_millis(on_period).await;

        led.set_low();
        // Keep the LED off for the requested period.
        Timer::after_millis(off_period).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // Peripheral variable for the microcontroller.
    let p: Peripherals = embassy_rp::init(Default::default());
    // PIN_25 corresponds to the on-board LED of the Raspberry Pi Pico.
    // Where PIN_25 is the GPIO bit number, not the physical pin name.
    let led: Output<'_> = Output::new(p.PIN_25, Level::Low);

    // Start the blinker task with 500-millisecond on and off periods.
    spawner.spawn(blinker(led, 500, 500)).unwrap();
}
