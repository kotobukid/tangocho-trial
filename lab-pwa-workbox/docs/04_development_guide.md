# 04. 開発ガイドとトラブルシューティング

Service Worker の開発における注意点と検証方法について説明します。

## 安全なコンテキスト (Secure Context)

Service Worker は、ブラウザのセキュリティ制限により以下のいずれかの環境でしか動作しません：
- **localhost** (127.0.0.1)
- **HTTPS** で配信されているサイト

### ポート番号とオリジン
PWA のキャッシュや Service Worker は「オリジン（ドメイン + ポート番号）」単位で分離されます。
- `localhost:8000` と `localhost:8001` は別のアプリとして扱われます。
- 複数のアプリを並行してデバッグする場合は、ポート番号を分けることでキャッシュの混在を防げます。

## スマホからの検証

Android スマートフォンで検証する場合、USB 接続と Chrome の **Port Forwarding** 機能を利用するのが最も確実です。

1. **adb のインストール**: PC (Ubuntu 等) に `adb` をインストールします (`sudo apt install adb`)。
2. **USB デバッグの有効化**: スマートフォンの設定から「USBデバッグ」を有効にします。
3. **Port Forwarding の設定**: PC の Chrome で `chrome://inspect/#devices` を開き、スマートフォンの `8000` ポートを PC の `localhost:8000` に転送します。
4. **アクセス**: スマートフォンの Chrome で `http://localhost:8000` を開きます。
   - `localhost` として扱われるため、HTTP のままでも Service Worker が動作します。

## よくあるエラーと対策

### 1. Service Worker の消失
`trunk serve` はビルド完了後に `dist/` をクリーンアップする挙動があるため、`post_build` で生成した `sw.js` が消えてしまうことがあります。
- **対策**: `sh build_full_pwa.sh` でビルドし、`dist/` ディレクトリを `python3 -m http.server` 等でホストして動作確認してください。

### 2. スクリプトの評価エラー (Evaluation Error)
`sw.js` 内で ES Modules (`import`) を使用すると、環境によってエラーになることがあります。
- **対策**: `importScripts` を使用して CDN から Workbox を読み込み、グローバル変数 `workbox` を介して機能を使用します。

### 3. キャッシュストレージの Status が空 ("")
Chrome の開発者ツールで、API レスポンスの Status 列が空欄になることがあります。
- **原因**: Workbox の内部的な挙動や、不透明なレスポンス (Opaque Responses) が原因ですが、オフラインでデータが表示されていれば問題ありません。
