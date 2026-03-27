# lab-leptos-trunk
Leptos 0.7 と Trunk を使ったフロントエンドの最小構成を検証するクレートです。

## 検証結果 (2026-03-27 完了)
- **Trunk によるビルドプロセスの理解**: 完了。`Trunk.toml` による設定やコマンドライン引数によるオーバーライドを確認。
- **wasm-opt による最適化**: 完了。デフォルト設定で約 63KB まで圧縮され、実用的なサイズであることを確認。
- **Leptos 0.7 (CSRモード) の動作**: 完了。シンプルなカウンタアプリがブラウザ上で正常に動作。
- **GitHub Pages へのデプロイ**: 完了。
    - サブパス (`/tangocho-trial/`) での公開には `public_url` 設定が必須。
    - GitHub Actions を利用した自動デプロイを構築。
    - `permissions: contents: write` の設定と、GitHub リポジトリ側での `Settings > Pages > Build and deployment > Branch` の設定が必要。
    - Node.js 24 への移行警告に対応済み。

## 実装内容
- `leptos = { version = "0.7", features = ["csr"] }`
- `console_error_panic_hook`: ブラウザコンソールへのパニック出力
- `Trunk.toml`: `wasm-opt = "version_116"` を指定し、`public_url` を設定。

## GitHub Pages へのデプロイ設定まとめ
GitHub Pages でサブパスを利用する場合の決定版設定：

1. **`Trunk.toml`**:
   ```toml
   [build]
   public_url = "/tangocho-trial/"
   ```

2. **GitHub Actions (`.github/workflows/deploy.yml`)**:
   ```yaml
   - name: Build with Trunk
     run: |
       cd lab-leptos-trunk
       trunk build --release --public-url /tangocho-trial/
   ```

3. **リポジトリ設定**:
   - `Settings > Pages` で `Source` を `Deploy from a branch` にし、`gh-pages` ブランチを選択する。

### ブランチ運用と `dist/` の扱い
GitHub Pages へのデプロイには、主に2つの方法があります。

1. **GitHub Actions を使う場合 (推奨)**
   - ブランチ名やタグ名に `pub` を含む場合にのみ自動ビルド・デプロイが走るように設定しています (`.github/workflows/deploy.yml`)。
   - デプロイのために `permissions: contents: write` を設定し、GitHub Actions が `gh-pages` ブランチにプッシュできるようにしています。
   - 資源節約のため、`Swatinem/rust-cache` を導入して依存関係のビルド結果をキャッシュするようにしました。
   - `trunk build --release` を実行し、生成された `dist/` を `gh-pages` ブランチに自動デプロイします。
   - この場合、`.gitignore` で `dist` は常に無視して構いません（リポジトリを汚さずに済みます）。

2. **手動で `gh-pages` ブランチにコミットする場合**
   - 開発ブランチでは `dist/` を `.gitignore` に含め、`gh-pages` ブランチのみで `dist/` 内のファイルを管理することになります。
   - ただし、この運用は手動ミスが起きやすいため、GitHub Actions の利用を強く推奨します。

検証用としては、まずは `.gitignore` で `dist` を除外し、ローカルでビルドして動作確認することに専念しましょう。
