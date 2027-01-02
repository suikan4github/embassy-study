# blinkの再編版

タスクを二つspawnした。

## タスク間の共有変数

`PERIODS`は、点灯時間`on_period`と消灯時間`off_period`をミリ秒単位で保持する共有変数です。どちらも`u32`で、初期値は500です。同じExecutorのタスクから次のように読み書きできます。

```rust
let (on_period, off_period) = PERIODS.lock(|periods| {
    let periods = periods.borrow();
    (periods.on_period, periods.off_period)
});

PERIODS.lock(|periods| {
    let mut periods = periods.borrow_mut();
    periods.on_period = 300;
    periods.off_period = 700;
});
```

ロックや`RefCell`の借用を保持したまま`await`しないでください。`ThreadModeRawMutex`は同じコアのスレッドモードで動くタスク間専用であり、割り込みや別コアからはアクセスできません。現在の点滅タスクは従来どおり引数の周期を使い、`PERIODS`の変更は反映されません。