# WSL 2 (Windows 11) Ubuntu 環境での設定
WSL2環境でRaspberry Pi PicoのBOOTSELモードを使用するための設定方法を説明します。

## 前提条件
- Windows 11 がインストールされています。
- WSL 2 が有効になっています。
- Ubuntu が WSL 2 上で動作しています。

## 問題
WSL2環境では、USBデバイスが直接認識されないため、Raspberry Pi PicoをBOOTSELモードで接続してもWSLからは見えません。そのため、Picoへの書き込みやデバッグができません。マウントを手作業で行うこともできますが、毎回の手順が煩雑になります。

そこで、usbipdを使用してUSBデバイスをWSLから認識させます。usbipdは、Windows側でUSBデバイスを共有し、WSL側からアクセスできるようにするツールです。

## Windowsへのusbipdのインストールと設定

まず、usbipdをインストールします。

```sh
winget install --interactive --exact dorssel.usbipd-win
```

次に、PowerShellを管理者権限で開き、Raspberry Pi PicoをBOOTSELモードで接続した状態で、以下のコマンドを実行します。

```powershell
usbipd list
```

これにより、接続されているUSBデバイスの一覧が表示されます。Raspberry Pi Picoが表示されていることを確認します。

表示されたら、以下のコマンドでPicoをWSLに接続します。

```powershell
usbipd bind -b <BusID>
usbipd attach --wsl --hardware-id 2e8a:0003 --auto-attach
```

`<BusID>`には、先ほどの一覧で確認したPicoのバスIDを指定します。

これで、BOOTSELモードのPicoをUSBポートに挿すと、PicoがWSLから認識されるようになります。
## WSL側での設定

まず、マウント先のディレクトリを作成します。
```sh
sudo mkdir -p /run/media/${USER}/RPI-RP2
sudo chown -R ${USER}:${USER} /run/media/${USER}/
```

次に、udevルールを作成して、Picoが接続されたときに自動的にマウントされます。
なお、このコードではファイルへの書き込み時に`${USER}`や`id -u`、`id -g`が展開されるようにするため、シングルクォートではなくダブルクォートを使用します。

スクリプト内で実行すると正常に動作しないため、必ずシェル上で直接実行してください。
```sh
sudo tee /etc/udev/rules.d/99-rpi-rp2-automount.rules << EOF
ACTION=="add", SUBSYSTEM=="block", ENV{ID_FS_LABEL}=="RPI-RP2", RUN+="/usr/bin/systemd-mount --no-block --automount=no -o uid=$(id -u),gid=$(id -g),flush /dev/%k /run/media/${USER}/RPI-RP2"
ACTION=="remove", SUBSYSTEM=="block", ENV{ID_FS_LABEL}=="RPI-RP2", RUN+="/usr/bin/systemd-mount --umount /run/media/${USER}/RPI-RP2"
EOF
sudo udevadm control --reload-rules
```

これで、Raspberry Pi PicoをBOOTSELモードで接続すると、自動的に`/run/media/${USER}/RPI-RP2`にマウントされるようになります。
