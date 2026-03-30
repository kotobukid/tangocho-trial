# 01. Workbox 概要とプロジェクト構成

このドキュメントでは、`lab-pwa-workbox` クレートにおける Workbox の統合方法と Service Worker の役割について説明します。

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
- `index.html`: Service Worker の登録スクリプトと PWA 用のメタタグ。
- `build_full_pwa.sh`: ビルドとアセット注入を一括で行うスクリプト。
