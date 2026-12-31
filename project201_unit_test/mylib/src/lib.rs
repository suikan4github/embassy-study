#![no_std]

use embassy_rp::gpio::Output;
use embassy_time::Timer;

trait BlinkIo {
    fn set_high(&mut self);
    fn set_low(&mut self);
    async fn wait_millis(&mut self, millis: u64);
}

struct EmbassyBlinkIo<'a> {
    led: &'a mut Output<'static>,
}

impl BlinkIo for EmbassyBlinkIo<'_> {
    fn set_high(&mut self) {
        self.led.set_high();
    }

    fn set_low(&mut self) {
        self.led.set_low();
    }

    async fn wait_millis(&mut self, millis: u64) {
        Timer::after_millis(millis).await;
    }
}

pub async fn blinker(led: &mut Output<'static>, on_period: u64, off_period: u64) {
    let mut io = EmbassyBlinkIo { led };
    blinker_with(&mut io, on_period, off_period).await;
}

async fn blinker_with<I: BlinkIo>(io: &mut I, on_period: u64, off_period: u64) {
    io.set_high();
    io.wait_millis(on_period).await;

    io.set_low();
    io.wait_millis(off_period).await;
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::{BlinkIo, blinker_with};
    use std::vec::Vec;

    // テスト結果記録用のイベント列挙型
    // 処理のためにいくつかのtraitを実装している。
    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        High,
        Low,
        Wait(u64),
    }

    // モック用のI/O構造体
    // イベントのヒストリーを記録する。
    #[derive(Default)]
    struct MockIo {
        events: Vec<Event>,
    }

    // モック用の構造体であるMocIOは、blinker_withに渡せるように
    // BlinkIoトレイトを実装しなければならない。
    // この実装ではメソッドが呼ばれる度にそれをベクターに記録している。
    impl BlinkIo for MockIo {
        fn set_high(&mut self) {
            self.events.push(Event::High);
        }

        fn set_low(&mut self) {
            self.events.push(Event::Low);
        }

        async fn wait_millis(&mut self, millis: u64) {
            self.events.push(Event::Wait(millis));
        }
    }

    #[test]
    fn blinker_sets_led_and_waits_in_order() {
        // モックI/Oを初期化する。
        let mut io = MockIo::default();

        // async関数であるblinker_withを同期的に実行するためにblock_onを使う。
        // この関数では問題ないが、実際に非同期環境で使う場合は
        // 適切なExecutor上でawaitする必要がある。
        futures::executor::block_on(blinker_with(&mut io, 500, 400));

        // blinker_withが正しく順序通りにイベントを記録していることを確認する。
        assert_eq!(
            io.events,
            [Event::High, Event::Wait(500), Event::Low, Event::Wait(400)]
        );
    }
}
