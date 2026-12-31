#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{Peripherals, gpio::{Level, Output}};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::task]
async fn blinker(mut led: Output<'static>, on_period: u64, off_period: u64) {
    loop {
        led.set_high();
        Timer::after_millis(on_period).await;

        led.set_low();
        Timer::after_millis(off_period).await;
    }
}


#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p: Peripherals = embassy_rp::init(Default::default());
    let led: Output<'_> = Output::new(p.PIN_25, Level::Low);

    spawner.spawn(blinker(led, 500, 500)).unwrap();
}
