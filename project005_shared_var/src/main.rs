#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::{Peripherals, gpio::{Input, Level, Output, Pull}};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

use core::cell::RefCell;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::blocking_mutex::Mutex;

#[allow(dead_code)]
struct Periods {
    on_period: u64,
    off_period: u64,
}

#[allow(dead_code)]
static PERIODS: Mutex<ThreadModeRawMutex, RefCell<Periods>> = Mutex::new(RefCell::new(Periods {
    on_period: 500,
    off_period: 500,
}));


#[embassy_executor::task()]
async fn blink_task(mut led: Output<'static>) {
    loop {
        let mut on_period = 0;
        let mut off_period = 0;

        // PERIODSグローバル変数をロックし、on_periodとoff_periodを取得する。
        PERIODS.lock(|periods: &RefCell<Periods>| {
            on_period = periods.borrow().on_period ;
            off_period = periods.borrow().off_period ;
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

        PERIODS.lock(|periods: &RefCell<Periods>| {
            let mut periods = periods.borrow_mut();
            if switch_is_high {
                periods.on_period = 125;
                periods.off_period = 500;
            } else {
                periods.on_period = 500;
                periods.off_period = 125;
            }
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
