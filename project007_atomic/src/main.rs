#![no_std]
#![no_main]

// Package providing functionality to start tasks.
use embassy_executor::Spawner;
// Package for GPIO control and peripheral access.
use embassy_rp::{
    Peripherals,
    gpio::{Input, Level, Output, Pull},
};
// Package for timer functionality.
use embassy_time::Timer;
// Link implicitly used packages.
use {defmt_rtt as _, panic_probe as _};

// Synchronization primitives for sharing periods between tasks.
use core::sync::atomic::{AtomicU32, Ordering};

// LED on and off periods stored in atomic variables.
struct Periods {
    on: AtomicU32,
    off: AtomicU32,
}

static SHARED_PERIODS: Periods = Periods {
    on: AtomicU32::new(500),
    off: AtomicU32::new(500),
};

// Task that blinks the LED using the shared atomic periods.
#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        // Receive values from the atomic members of the global PERIODS variable.
        let on_period = SHARED_PERIODS.on.load(Ordering::Relaxed);
        let off_period = SHARED_PERIODS.off.load(Ordering::Relaxed);

        // LED of the Raspberry Pi Pico is active-high.
        led.set_high();
        Timer::after_millis(on_period.into()).await;

        led.set_low();
        Timer::after_millis(off_period.into()).await;
    }
}

// Task that updates the atomic blink periods according to the switch state.
#[embassy_executor::task]
async fn read_switch_task(switch: Input<'static>) {
    loop {
        let switch_is_high = switch.is_high();
        let on_period = if switch_is_high { 125 } else { 500 };
        let off_period = if switch_is_high { 500 } else { 125 };

        // Store values in the atomic members of the global PERIODS variable.
        SHARED_PERIODS.on.store(on_period, Ordering::Relaxed);
        SHARED_PERIODS.off.store(off_period, Ordering::Relaxed);

        // Wait briefly before reading the switch again.
        Timer::after_millis(100).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // Peripheral variable for the microcontroller.
    let p: Peripherals = embassy_rp::init(Default::default());
    // PIN_25 corresponds to the on-board LED of the Raspberry Pi Pico.
    // Where PIN_25 is the GPIO bit number, not the physical pin name.
    let mut led_ok: Output<'_> = Output::new(p.PIN_25, Level::Low);
    // GPIO pins for the blinking LED and switch.
    let led1: Output<'_> = Output::new(p.PIN_9, Level::Low);
    let switch: Input<'_> = Input::new(p.PIN_4, Pull::Up);

    // Turn on the OK LED initially.
    led_ok.set_high();

    // Start the LED and switch tasks.
    spawner.spawn(blink_task(led1)).unwrap();

    spawner.spawn(read_switch_task(switch)).unwrap();

    // Keep the main task alive after starting the tasks.
    core::future::pending::<()>().await;
}
