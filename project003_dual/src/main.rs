#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{Peripherals, gpio::{Level, Output}};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

// プールサイズは、このタスクから最大いくつのインスタンスを作るかを指定する。
// デフォルトではpool_size=1。pool_sizeを超えてタスクを作ろうとすると、
// spawner.spanがResult(err)を返す。
#[embassy_executor::task(pool_size=2)]
async fn blink_task(mut led: Output<'static>, on_period: u64, off_period: u64) {
    loop {
        led.set_high();
        let a_timer: Timer = Timer::after_millis(on_period);
        a_timer.await;

        led.set_low();
        Timer::after_millis(off_period).await;
    }
}


#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p: Peripherals = embassy_rp::init(Default::default());
    let mut led_ok: Output<'_> = Output::new(p.PIN_25, Level::Low);
    let led1: Output<'_> = Output::new(p.PIN_9, Level::Low);
    let led2: Output<'_> = Output::new(p.PIN_15, Level::Low);

    // 初期状態ではOKランプを点灯させる。
    led_ok.set_high();

    // spawner.span()がエラーを返したら、led_panicを点灯させる。
    if spawner.spawn(blink_task(led1, 500, 500)).is_err() {
        led_ok.set_low();
    }

    if spawner.spawn(blink_task(led2, 500, 400)).is_err() {
        led_ok.set_low();
    }

    core::future::pending::<()>().await;
}
