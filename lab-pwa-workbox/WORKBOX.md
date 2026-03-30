# Workbox 概要とプロジェクト構成

このドキュメントでは、`lab-pwa-workbox` クレートにおける Workbox の統合方法と Service Worker のビルドプロセスについて説明します。

## Workbox とは

[Workbox](https://developer.chrome.com/docs/workbox/) は、Google が提供する Service Worker を構築・管理するためのライブラリセットです。
Service Worker の複雑なキャッシュ戦略（Cache-First, Network-First, Stale-While-Revalidate など）や、ビルドプロセスに合わせたアセットのプリキャッシュ管理を容易にします。

## プロジェクト構成

このプロジェクトでは、**Trunk** (Rust WASM ビルドツール) と **Workbox CLI** を組み合わせて PWA 対応を実現しています。

### 主要なファイル

- `sw.js`: Service Worker のソースファイル（テンプレート）。
- `workbox-config.js`: Workbox CLI 用の設定ファイル。
- `Trunk.toml`: `post_build` フックを使用して Workbox を実行する設定が含まれます。
- `manifest.json`: PWA の基本情報（アプリ名、アイコン等）。

## ビルドフロー

ビルドは以下のステップで自動化されています：

1. **Trunk ビルド**: `trunk build` により、Rust コードが WASM にコンパイルされ、JS や CSS と共に `dist/` ディレクトリに配置されます。
2. **Workbox 注入 (injectManifest)**: `Trunk.toml` の `post_build` フックにより `workbox-cli` が実行されます。
   - `dist/` 内のビルドアセット（`.wasm`, `.js`, `.png` など）をスキャン。
   - アセットのハッシュ値を含む「プリキャッシュリスト」を生成。
   - `sw.js` (ソース) の `self.__WB_MANIFEST` の位置にリストを流し込み、`dist/sw.js` (成果物) を出力します。

## キャッシュ戦略

`sw.js` では以下の戦略を定義しています（適宜変更可能）：

- **プリキャッシュ**: ビルド時に生成されたファイルはインストール時にキャッシュされ、オフラインでも即座に利用可能になります。
- **Navigation**: ページ遷移 (`navigate`) は `NetworkFirst` 戦略をとり、最新の状態を優先しつつオフライン時にはキャッシュを返します。
- **API**: `/api/` へのリクエストは `NetworkFirst` を使用します。

## 開発時の注意点とトラブルシューティング

### `trunk serve` における Service Worker の消失
Trunk の現在の仕様では、`post_build` フックで生成された `dist/sw.js` が、その後のクリーンアップ処理によって削除されることがあります。
そのため、Service Worker の動作確認（オフライン動作など）を行う場合は、以下の手順を推奨します：

1. `trunk build --release` でビルドを完了させる。
2. `npx -y workbox-cli injectManifest workbox-config.js` を手動で実行して `dist/sw.js` を確実に生成する。
3. `dist/` ディレクトリの中身を、他の Web サーバー（`python -m http.server` など）でホストする。

### Service Worker の実行エラー (Evaluation Error)
`sw.js` 内で標準的な ES Modules (`import`) を使用すると、ブラウザが Service Worker スクリプトを評価する際にエラーを投げることがあります。
これを回避するため、本プロジェクトでは以下の対策を行っています：

- `importScripts` を使用して CDN から Workbox ライブラリを読み込む。
- モジュール版ではなく、グローバル変数を介して Workbox の機能にアクセスする。

### 安全なコンテキスト (Secure Context)
Service Worker は `localhost` または `HTTPS` 経由で提供されている必要があります。
ローカル IP アドレス（例: `192.168.x.x`）でアクセスした場合、Service Worker は登録されません。
- **localhost**: ポート番号に関わらず（例: `localhost:8000`, `localhost:9000`）安全なコンテキストとみなされます。
- **スマホからの検証**: PC と USB 接続し、Chrome の Port Forwarding 機能を利用してスマホ側でも `localhost` としてアクセスするのが最も簡便です。
- **オフライン動作の持続**: 一度 Service Worker がインストールされアセットがキャッシュされると、USB ケーブルを抜いたりサーバーを停止したりしても、ブラウザはキャッシュからコンテンツを表示し続けます。これは Service Worker がネットワークリクエストを横取りし、ローカルに保存されたデータを返しているためです。
- **オリジンとポート番号**: PWA のキャッシュや Service Worker は「オリジン（ドメイン + ポート番号）」単位で分離されます。異なるアプリを `localhost:8000` で使い回すと、古いアプリの Service Worker が新しいアプリの動作を阻害する「キャッシュの混在」が発生する可能性があります。複数のアプリを並行してデバッグする場合は、ポート番号を分ける（例: `8000`, `8001` ...）ことを推奨します。
- **LocalStorage との連携**: Service Worker によるオフライン動作（ファイルのキャッシュ）に加えて、`gloo-storage` 等を使用してデータを LocalStorage に保存することで、オフライン環境でもユーザーの入力（回答記録や設定など）を維持することが可能です。

## オフラインデータ保存の検証 (Storage)

`lab-pwa-workbox` では以下のデータ永続化を検証しました：

1. **LocalStorage (gloo-storage)**:
   - シンプルな値（クリックカウント）の保存。
   - 構造化データ（`Vec<Todo>`）の JSON シリアライズ保存。
   - Leptos の `Effect` を利用した、シグナル変更時の自動保存。

2. **IndexedDB (web-sys)**:
   - ブラウザ標準の Key-Value ストア。
   - `web-sys` を使用した非同期操作（Promise 変換）の検証。
   - Todo 追加時にバックグラウンドで IndexedDB にも保存されることを確認。

3. **注意点**:
   - PWA がオフラインで動作していても、LocalStorage はブラウザのオリジンに紐付いて維持されます。
   - 大容量のデータを保存する場合や、高度なクエリが必要な場合は IndexedDB の利用を検討してください。
   - Rust では `indexed-db` クレートが存在しますが、Leptos 0.7 等とメソッド名が競合する場合があります。その場合、`web-sys` を直接使用して IndexedDB を操作することが可能です（`lab-pwa-workbox/src/main.rs` に実装例を記載）。

## Service Worker のライフサイクルと更新

### なぜオフラインで動き続けるのか
Service Worker はブラウザによって「インストール」されるバックグラウンドスクリプトです。一度インストールが完了すると：
1. 通信経路（Port Forwarding 等）が切れても、ブラウザ内部に Service Worker とキャッシュが残ります。
2. 次回アクセス時、Service Worker が起動し、保存済みの `dist/` アセット（WASM等）を返します。
3. これにより、完全にオフラインの状態でもアプリを起動・使用することが可能になります。

### キャッシュの更新
アプリを更新（再ビルド）した場合の挙動は以下の通りです：
1. 新しい `sw.js` がサーバーに配置されます。
2. ブラウザが `sw.js` の変更を検知すると、新しい Service Worker がバックグラウンドでインストールされます。
3. 新しい Service Worker は「待機中」状態になり、古い Service Worker が制御しているタブがすべて閉じられるか、手動で `skipWaiting()` が実行されるまで入れ替わりません。
4. 入れ替わった時点で、古いキャッシュが削除され、新しいアセットが使用されるようになります。

## コマンド

```bash
# ビルド
trunk build --release

# Workbox のみを手動で実行（dist/ が存在する場合）
npx -y workbox-cli injectManifest workbox-config.js
```
