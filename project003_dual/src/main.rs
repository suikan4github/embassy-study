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

// The pool size specifies the maximum number of instances that can be created
// from this task. The default pool_size is 1. Attempting to create more instances
// than pool_size will make spawner.spawn() return Err.
#[embassy_executor::task(pool_size=2)]
async fn blink_task(mut led: Output<'static>, on_period: u64, off_period: u64) {
    loop {
        // LED of the Raspberry Pi Pico is active-high.
        led.set_high();
        let a_timer: Timer = Timer::after_millis(on_period);
        a_timer.await;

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
    let mut led_ok: Output<'_> = Output::new(p.PIN_25, Level::Low);
    // GPIO pins for the two blinking LEDs.
    let led1: Output<'_> = Output::new(p.PIN_9, Level::Low);
    let led2: Output<'_> = Output::new(p.PIN_15, Level::Low);

    // Turn on the OK LED initially.
    led_ok.set_high();

    // If spawner.spawn() returns an error, turn off the OK LED.
    if spawner.spawn(blink_task(led1, 500, 500)).is_err() {
        led_ok.set_low();
    }

    if spawner.spawn(blink_task(led2, 500, 400)).is_err() {
        led_ok.set_low();
    }

    core::future::pending::<()>().await;
}
