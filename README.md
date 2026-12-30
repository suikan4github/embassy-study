# embassy-strudy
RustのEmbassyフレームワークを学ぶための自習用リポジトリ。複数のプロジェクトを含む。

## テスト済み環境
- Fedora 45 (Kinoite)
- Ubuntu 26.04


## 事前の準備
Ubuntuの場合、以下のコマンドを実行して必要なパッケージをインストールする。
```sh
sudo apt update
sudo apt install git docker-compose-v2 docker-buildx 
```

## コンテナ
コンテナイメージは、`ghcr.io/suikan4github/embassy-thumb-container:latest` を使用する。

このコンテナには標準的なRust開発環境に加えて、ARMターゲットや必要なツールがあらかじめインストールされている。
詳細は　[embassy-thumb-containerリポジトリ](https://github.com/suikan4github/embassy-thumb-container)を参照。

## devcontainer.json
FedoraとUbuntuの二つのデスクトップ環境で使用するため、`.devcontainer`配下にサブフォルダを作ってそれぞれの環境用の設定を置いてある。

コンテナ起動時にVS Codeがどちらを使うかユーザーに問い合わせる。


## プロジェクトの作成
プロジェクト名をコマンドラインで指定して作る場合はコンテナ内で以下のコマンドを実行する。


```sh
cd /workspaces/embassy-study

cargo generate --git https://github.com --name project00_turn_on
```
