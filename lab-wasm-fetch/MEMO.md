# lab-wasm-fetch
WASM 環境での HTTP 通信（Fetch API）ライブラリを比較検証するクレートです。

## 検証目的
- gloo-net vs web-sys (Fetch API) の比較
- シリアライズ/デシリアライズ（serde）の容易さ
- 非同期通信のボイラープレート量の確認
