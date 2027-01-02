#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{
    Peripherals,
    gpio::{Input, Level, Output, Pull},
};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

use core::cell::Cell;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;

#[derive(Clone, Copy, Debug)]
struct Periods {
    on: u64,
    off: u64,
}

static SHARED_PERIODS: Mutex<ThreadModeRawMutex, Cell<Periods>> =
    Mutex::new(Cell::new(Periods { on: 500, off: 500 }));

#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        // PERIODSグローバル変数をロックし、on_periodとoff_periodを取得する。
        let p = SHARED_PERIODS.lock(|periods| periods.get());

        led.set_high();
        Timer::after_millis(p.on).await;

        led.set_low();
        Timer::after_millis(p.off).await;
    }
}

#[embassy_executor::task]
async fn read_switch_task(switch: Input<'static>) {
    loop {
        let switch_is_high = switch.is_high();

        let p: Periods = if switch_is_high {
            Periods { on: 125, off: 500 }
        } else {
            Periods { on: 500, off: 125 }
        };

        SHARED_PERIODS.lock(|periods| {
            periods.set(p);
        });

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
