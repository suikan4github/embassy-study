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

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        High,
        Low,
        Wait(u64),
    }

    #[derive(Default)]
    struct MockIo {
        events: Vec<Event>,
    }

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

    struct NoopWake;

    impl std::task::Wake for NoopWake {
        fn wake(self: std::sync::Arc<Self>) {}
    }

    fn poll_ready<F: core::future::Future>(future: F) -> F::Output {
        let waker = std::task::Waker::from(std::sync::Arc::new(NoopWake));
        let mut context = std::task::Context::from_waker(&waker);
        let mut future = std::boxed::Box::pin(future);

        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("mock blinker future should be immediately ready"),
        }
    }

    #[test]
    fn blinker_sets_led_and_waits_in_order() {
        let mut io = MockIo::default();

        poll_ready(blinker_with(&mut io, 500, 400));

        assert_eq!(
            io.events,
            [Event::High, Event::Wait(500), Event::Low, Event::Wait(400)]
        );
    }
}
