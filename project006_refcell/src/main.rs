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
use core::cell::RefCell;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;

// LED on and off periods.
struct Periods {
    on: u64,
    off: u64,
}

static SHARED_PERIODS: Mutex<ThreadModeRawMutex, RefCell<Periods>> =
    Mutex::new(RefCell::new(Periods { on: 500, off: 500 }));

// Task that blinks the LED using the shared periods.
#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        let mut on_period = 0;
        let mut off_period = 0;

        // Lock the shared PERIODS variable and read on_period and off_period.
        SHARED_PERIODS.lock(|periods| {
            let local_periods = periods.borrow();

            on_period = local_periods.on;
            off_period = local_periods.off;
        });

        // LED of the Raspberry Pi Pico is active-high.
        led.set_high();
        Timer::after_millis(on_period).await;

        led.set_low();
        Timer::after_millis(off_period).await;
    }
}

// Task that updates the blink periods according to the switch state.
#[embassy_executor::task]
async fn read_switch_task(switch: Input<'static>) {
    loop {
        let switch_is_high = switch.is_high();
        let on_period = if switch_is_high { 125 } else { 500 };
        let off_period = if switch_is_high { 500 } else { 125 };

        SHARED_PERIODS.lock(|periods| {
            let mut local_periods = periods.borrow_mut();

            local_periods.on = on_period;
            local_periods.off = off_period;
        });
        // Read the switch state and update PERIODS here.
        // For example, shorten the blink period when the switch is pressed.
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
