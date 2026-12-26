## ツール類のインストール。
コンテナに対して1度だけ行う。`.vscode/Dockerfile`に追加済み。

```sh
# このコマンドはDockerfileで宣言している。
# 1. elf2uf2-rsをビルドするために必要なツールのインストール。
sudo apt-get update && sudo apt-get install -y pkg-config libudev-dev

# 以下は devcontainer.jsonのpostCreateCommandで実行している。
# 2. Raspberry Pi Pico (RP2040 / Cortex-M0+) 用のコンパイルターゲットを追加
rustup target add thumbv6m-none-eabi

# 3. プロジェクトテンプレート生成ツールを導入
cargo install cargo-generate

# 4. 書き込みツールを導入（どちらか使う方をインストール）
# ・BOOTSELモード＋USBケーブルでUF2ファイルを生成・書き込みする場合
cargo install elf2uf2-rs
# ・Debug Probe (SWD) を使う場合
# cargo install probe-rs-tools
```

## プロジェクトの作成

プロジェクト名をコマンドラインで指定して作る。

```sh
cd /workspaces/embassy-study

# プロジェクト名を聞かれたら「project01_blink」と入力（または --name で指定）
cargo generate --git https://github.com --name project01_blink
```

## パスの設定
ルートフォルダ `/workspace`をワーキングディレクトリとする場合、作成した`project01_blink`のコード補完やエラーチェックを有効にするため、`.vscode/settings.json`にpathを追加する。

なお、この宣言はdevcontainer.jsonで行なっているので、手動でやる必要はない。

```json
{
  "rust-analyzer.linkedProjects": [
    "./既存のx86プロジェクト/Cargo.toml",
    "./project01_blink/Cargo.toml"
  ]
}
```

## ビルド
```sh
cd /workspaces/embassy-study/project01_blink
cargo build
```
