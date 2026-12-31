#![no_std]

use embassy_rp::gpio::Output;
use embassy_time::Timer;

pub async fn blinker(led: &mut Output<'static>, on_period: u64, off_period: u64) {
    led.set_high();
    Timer::after_millis(on_period).await;

    led.set_low();
    Timer::after_millis(off_period).await;
}
