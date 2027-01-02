#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{
    Peripherals,
    gpio::{Input, Level, Output, Pull},
};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

use core::sync::atomic::{AtomicU32, Ordering};

struct Periods {
    on: AtomicU32,
    off: AtomicU32,
}

static SHARED_PERIODS: Periods = Periods {
    on: AtomicU32::new(500),
    off: AtomicU32::new(500),
};

#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        // グローバル変数PERIODSのAtomicメンバーから値を受け取る。
        let on_period = SHARED_PERIODS.on.load(Ordering::Relaxed);
        let off_period = SHARED_PERIODS.off.load(Ordering::Relaxed);

        led.set_high();
        Timer::after_millis(on_period.into()).await;

        led.set_low();
        Timer::after_millis(off_period.into()).await;
    }
}

#[embassy_executor::task]
async fn read_switch_task(switch: Input<'static>) {
    loop {
        let switch_is_high = switch.is_high();
        let on_period = if switch_is_high { 125 } else { 500 };
        let off_period = if switch_is_high { 500 } else { 125 };

        // グローバル変数PERIODSのAtomicメンバーに値を格納する。
        SHARED_PERIODS.on.store(on_period, Ordering::Relaxed);
        SHARED_PERIODS.off.store(off_period, Ordering::Relaxed);

        // ちょっと待機
        Timer::after_millis(100).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p: Peripherals = embassy_rp::init(Default::default());
    let mut led_ok: Output<'_> = Output::new(p.PIN_25, Level::Low);
    let led1: Output<'_> = Output::new(p.PIN_9, Level::Low);
    let switch: Input<'_> = Input::new(p.PIN_4, Pull::Up);

    // 初期状態ではOKランプを点灯させる。
    led_ok.set_high();

    spawner.spawn(blink_task(led1)).unwrap();

    spawner.spawn(read_switch_task(switch)).unwrap();

    core::future::pending::<()>().await;
}
