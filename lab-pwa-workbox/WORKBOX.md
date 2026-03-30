# Workbox 概要とプロジェクト構成 (目次)

このドキュメントでは、`lab-pwa-workbox` クレートにおける Workbox の統合方法と PWA 実装の詳細について解説します。
内容は以下の各セクションに分割されています。

1. [01. Workbox 概要とプロジェクト構成](docs/01_overview.md)
   - Workbox の役割と、プロジェクト内の主要ファイルの役割。
2. [02. ビルドフロー](docs/02_build_flow.md)
   - Trunk と Workbox CLI を組み合わせたビルド手順と Service Worker の更新。
3. [03. キャッシュ戦略](docs/03_caching_strategies.md)
   - プリキャッシュ、Network-First、Stale-While-Revalidate の使い分け。
4. [04. 開発ガイドとトラブルシューティング](docs/04_development_guide.md)
   - 安全なコンテキスト、スマホ検証、よくあるエラーの解決策。
5. [05. オフラインデータ保存と API 検証](docs/05_storage_and_api.md)
   - LocalStorage、IndexedDB、API キャッシュの動作検証結果。
6. [06. PWA インストールとホーム画面への追加](docs/06_pwa_installation.md)
   - PWA のインストール要件、アイコン設定、ブラウザのサポート状況。

## コマンドの要約

```bash
# 全体のビルドを実行
sh build_full_pwa.sh
```
