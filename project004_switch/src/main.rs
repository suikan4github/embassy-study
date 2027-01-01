#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{Peripherals, gpio::{Input, Level, Output, Pull}};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::task]
async fn blinker(mut led: Output<'static>, switch : Input<'static>, on_period: u64, off_period: u64) {
    loop {
        if switch.is_high() {
            led.set_high();
            Timer::after_millis(on_period).await;

            led.set_low();
            Timer::after_millis(off_period).await;
        }
        else {
            led.set_high();
            Timer::after_millis(on_period/4).await;

            led.set_low();
            Timer::after_millis(off_period/4).await;            
        }

    }
}


#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p: Peripherals = embassy_rp::init(Default::default());
    let led: Output<'_> = Output::new(p.PIN_25, Level::Low);
    let switch: Input<'_> = Input::new(p.PIN_4, Pull::Up);

    spawner.spawn(blinker(led, switch, 500, 500)).unwrap();


    core::future::pending::<()>().await;
}
