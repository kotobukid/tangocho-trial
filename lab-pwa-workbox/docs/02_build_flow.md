# 02. ビルドフロー

`lab-pwa-workbox` におけるビルドは以下のステップで自動化されています。

## ビルド手順

1. **Trunk ビルド**: `trunk build` により、Rust コードが WASM にコンパイルされ、JS や CSS と共に `dist/` ディレクトリに配置されます。
2. **Workbox 注入 (injectManifest)**: `Trunk.toml` の `post_build` フックにより `workbox-cli` が実行されます。
   - `dist/` 内のビルドアセット（`.wasm`, `.js`, `.png` など）をスキャン。
   - アセットのハッシュ値を含む「プリキャッシュリスト」を生成。
   - `sw.js` (ソース) の `self.__WB_MANIFEST` の位置にリストを流し込み、`dist/sw.js` (成果物) を出力します。

## コマンド

```bash
# 全体のビルド（推奨）
sh build_full_pwa.sh

# 個別に実行する場合
trunk build --release
npx -y workbox-cli injectManifest workbox-config.js
```

## Service Worker の更新プロセス

アプリを更新（再ビルド）した場合の挙動は以下の通りです：

1. 新しい `sw.js` がサーバーに配置されます。
2. ブラウザが `sw.js` の変更を検知すると、新しい Service Worker がバックグラウンドでインストールされます。
3. 新しい Service Worker は「待機中」状態になり、古い Service Worker が制御しているタブがすべて閉じられるか、手動で `skipWaiting()` が実行されるまで入れ替わりません。
4. 入れ替わった時点で、古いキャッシュが削除され、新しいアセットが使用されるようになります。
