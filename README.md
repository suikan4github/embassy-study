# embassy-strudy
RustのEmbassyフレームワークを学ぶための自習用リポジトリ。複数のプロジェクトを含む。

## ツール類のインストール。
コンテナへのツールのインストールは、`.devcontainer/devcontainer.json`および`Dockerfile`で行っている。
詳細は当該ファイルのコメントを参照。

この二つのファイルからコンテナをビルドすると、

- RustのARMターゲットが追加される。
- cargo-generateやelf2uf2-rsなどのツールがインストールされる。
- VS Codeにrust-analyzer拡張機能が導入される。
- ホストの `/run/media` ディレクトリがコンテナにマウントされ、Picoにファームウェアを書き込めるようになる。


## パスの設定
ルートフォルダ `/workspace`をワーキングディレクトリとする場合、作成した`project01_blink`のコード補完やエラーチェックを有効にするため、`.vscode/settings.json`にpathを追加する。

例：
```json
{
  "rust-analyzer.linkedProjects": [
    "./project01_blink/Cargo.toml"
  ]
}
```


## プロジェクトの作成
プロジェクト名をコマンドラインで指定して作る。

```sh
cd /workspaces/embassy-study

cargo generate --git https://github.com --name project00_turn_on
```
