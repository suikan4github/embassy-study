# embassy-study
RustのEmbassyフレームワークを学ぶための自習用リポジトリ。複数のプロジェクトを含む。

## テスト済み環境
- Fedora 45 (Kinoite)
- Ubuntu 26.04


## 事前の準備
### Fedora用の事前準備
Fedoraの場合、VS Codeの設定を`Ctrl`+`,`で開き、`dev.containers.dockerPath`に`podman`を設定する。

または`settings.json`を直接編集して、以下の設定を追加する。

```json
  "dev.containers.dockerPath": "podman",
```


### Ubuntu用の事前準備
Ubuntuの場合、以下のコマンドを実行して必要なパッケージをインストールする。
```sh
sudo apt update
sudo apt install git docker-compose-v2 docker-buildx 
sudo usermod -aG docker $USER
```
コマンド実行後、一度ログアウトすること。

## コンテナ
コンテナイメージは、`ghcr.io/suikan4github/embassy-thumb-container:latest` を使用している。

このコンテナには標準的なRust開発環境に加えて、ARMターゲットや必要なツールがあらかじめインストールされている。
詳細は　[embassy-thumb-containerリポジトリ](https://github.com/suikan4github/embassy-thumb-container)を参照。

## devcontainer.json
Fedora, Ubuntu, WSLの3つのデスクトップ環境で使用するため、`.devcontainer`配下にサブフォルダを作ってそれぞれの環境用の設定を置いてある。

VS Codeはコンテナ起動時にどれを使うかユーザーに問い合わせる。

以下の環境で試験した。
- Fedora 45 (Kinoite)
- Ubuntu 26.04 
- WSL 2 (Windows 11) Ubuntu

なお、WSL環境でRaspberry Pi Picoを使用する場合は、事前に[WSLでのBOOTSELモードの設定](WSL.md)を行って、PicoがWSLに自動的にマウントされるようにしておくと便利である。

## プロジェクトの作成
プロジェクト名をコマンドラインで指定して作る場合はコンテナ内で以下のコマンドを実行する。


```sh
cd /workspaces/embassy-study

cargo generate --git https://github.com --name project_foo
```
