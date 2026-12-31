# embassy-study
RustのEmbassyフレームワークを学ぶための自習用リポジトリです。複数のプロジェクトを含みます。

## テスト済み環境
- Fedora 45 (Kinoite)
- Ubuntu 26.04


## 事前の準備
### Fedora用の事前準備
Fedoraの場合は、VS Codeの設定を`Ctrl`+`,`で開き、`dev.containers.dockerPath`に`podman`を設定します。

または、`settings.json`を直接編集して、以下の設定を追加します。

```json
  "dev.containers.dockerPath": "podman",
```


### Ubuntu用の事前準備
Ubuntuの場合は、以下のコマンドを実行して必要なパッケージをインストールします。
```sh
sudo apt update
sudo apt install git docker-compose-v2 docker-buildx 
sudo usermod -aG docker $USER
```
コマンドの実行後は、一度ログアウトしてください。

## コンテナ
コンテナイメージには、`ghcr.io/suikan4github/embassy-thumb-container:latest` を使用しています。

このコンテナには、標準的なRust開発環境に加えて、ARMターゲットや必要なツールがあらかじめインストールされています。
詳細は、[embassy-thumb-containerリポジトリ](https://github.com/suikan4github/embassy-thumb-container)を参照してください。

## devcontainer.json
Fedora、Ubuntu、WSLの3つのデスクトップ環境で使用できるように、`.devcontainer`配下にサブフォルダを作成し、それぞれの環境用の設定を置いてあります。

VS Codeはコンテナ起動時に、どれを使用するかユーザーに問い合わせます。

以下の環境で動作確認を行いました。
- Fedora 45 (Kinoite)
- Ubuntu 26.04 
- WSL 2 (Windows 11) Ubuntu

なお、WSL環境でRaspberry Pi Picoを使用する場合は、事前に[WSLでのBOOTSELモードの設定](WSL2.md)を行うと、PicoがWSLに自動的にマウントされるため便利です。


