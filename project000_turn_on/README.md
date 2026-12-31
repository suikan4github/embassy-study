# LEDを点灯させるプロジェクト

## ビルドおよび実行
```sh
cd /workspaces/embassy-study/project000_turn_on
cargo build
cargo run
```
`cargo run`でUF2ファイルを生成し、BOOTSELモードのRasPi Picoへ自動で書き込む。PicoをUSB接続してから実行すること。`elf2uf2-rs -d`がPicoのマウント先を探して書き込むため、ローカルにはUF2ファイルを残さない。

Picoへ直接書き込まず、ローカルにUF2ファイルを生成する場合は、`.cargo/config.toml`のrunnerを`elf2uf2-rs`に切り替える。

# ファイル
## Cargo.toml


## memory.x

## build.rs


## .cargo/config.toml



## src/main.rs
