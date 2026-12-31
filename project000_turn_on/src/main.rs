#![no_std]
#![no_main]

// タスクを開始するための機能を提供するパッケージ。
use embassy_executor::Spawner;
// GPIO制御のためのパッケージ。
use embassy_rp::gpio::{Level, Output};
// 暗黙的に使われているパッケージをリンクするための宣言。
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // ペリフェラル変数を生成する。この変数はマイコンのペリフェラルを統括している。
    let p = embassy_rp::init(Default::default());
    // ペリフェラル変数からGPIO pin 25出力としてled変数を作り出す。
    // なお、PIN_25という名前であるが、これは物理ピンの名前ではなくGPIOのビット番号。
    let mut led = Output::new(p.PIN_25, Level::Low);

    // LEDを点灯させる。RasPi PicoのLEDはアクティブ・ハイ。
    led.set_high();

    // mainタスクを待機状態にする。
    // `::<()>`は、待機する型を指定している。ここでは単位型`()`を指定している。
    // pendingのシグネチャはpub fn pending<T>() -> Pending<T>となっており、
    // Tの型が決まらなければコンパイルに失敗する。ここでは`::<T>`として
    // Tには単位型`()`を指定している。実際のところこの行に限って言えば
    // Tには何を指定しても構わない。なぜなら待つのが目的であり処理は行わないからである。
    core::future::pending::<()>().await;
}
