#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{
    Peripherals,
    gpio::{Input, Level, Output, Pull},
};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

use core::cell::RefCell;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;

struct Periods {
    on: u64,
    off: u64,
}

static SHARED_PERIODS: Mutex<ThreadModeRawMutex, RefCell<Periods>> =
    Mutex::new(RefCell::new(Periods { on: 500, off: 500 }));

#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        let mut on_period = 0;
        let mut off_period = 0;

        // PERIODSグローバル変数をロックし、on_periodとoff_periodを取得する。
        SHARED_PERIODS.lock(|periods| {
            on_period = periods.borrow().on;
            off_period = periods.borrow().off;
        });

        led.set_high();
        Timer::after_millis(on_period).await;

        led.set_low();
        Timer::after_millis(off_period).await;
    }
}

#[embassy_executor::task]
async fn read_switch_task(switch: Input<'static>) {
    loop {
        let switch_is_high = switch.is_high();
        let on_period = if switch_is_high { 125 } else { 500 };
        let off_period = if switch_is_high { 500 } else { 125 };

        SHARED_PERIODS.lock(|periods| {
            periods.borrow_mut().on = on_period;
            periods.borrow_mut().off = off_period;
        });
        // スイッチの状態を読み取り、PERIODSを更新する処理をここに追加する。
        // 例えば、スイッチが押されている場合は点滅周期を短くするなど。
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
