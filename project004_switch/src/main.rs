#![no_std]
#![no_main]

// Package providing functionality to start tasks.
use embassy_executor::Spawner;
// Package for GPIO control and peripheral access.
use embassy_rp::{Peripherals, gpio::{Input, Level, Output, Pull}};
// Package for timer functionality.
use embassy_time::Timer;
// Link implicitly used packages.
use {defmt_rtt as _, panic_probe as _};

// Task that changes the LED blink rate according to the switch state.
#[embassy_executor::task]
async fn blinker(mut led: Output<'static>, switch : Input<'static>, on_period: u64, off_period: u64) {
    loop {
        if switch.is_high() {
            // LED of the Raspberry Pi Pico is active-high.
            led.set_high();
            // Keep the LED on for the requested period.
            Timer::after_millis(on_period).await;

            led.set_low();
            // Keep the LED off for the requested period.
            Timer::after_millis(off_period).await;
        }
        else {
            // Use a quarter of the normal period when the switch is low.
            led.set_high();
            Timer::after_millis(on_period/4).await;

            led.set_low();
            Timer::after_millis(off_period/4).await;
        }

    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // Peripheral variable for the microcontroller.
    let p: Peripherals = embassy_rp::init(Default::default());
    // PIN_25 corresponds to the on-board LED of the Raspberry Pi Pico.
    // Where PIN_25 is the GPIO bit number, not the physical pin name.
    let led: Output<'_> = Output::new(p.PIN_25, Level::Low);
    // Configure GPIO PIN_4 as an input with an internal pull-up.
    let switch: Input<'_> = Input::new(p.PIN_4, Pull::Up);

    // Start the blinker task with 500-millisecond on and off periods.
    spawner.spawn(blinker(led, switch, 500, 500)).unwrap();

    // Keep the main task alive after starting the blink task.
    core::future::pending::<()>().await;
}
