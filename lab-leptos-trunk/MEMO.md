# lab-leptos-trunk
Leptos 0.7 と Trunk を使ったフロントエンドの最小構成を検証するクレートです。

## 検証目的
- Trunk によるビルドプロセスの理解 (済)
- wasm-opt による最適化設定の確認 (済: 63KB程度まで圧縮)
- Leptos 0.7 (CSRモード) のハローワールド (済)
- GitHub Pages へのデプロイ準備 (済: dist/ フォルダをそのまま使用可能)

## 実装内容
- `leptos = { version = "0.7", features = ["csr"] }`
- `console_error_panic_hook`: ブラウザコンソールへのパニック出力
- `Trunk.toml`: `wasm-opt = "version_116"` を指定

## GitHub Pages へのデプロイ時の注意点
GitHub Pages で `/tangocho/` のようなサブパスで公開する場合、`Trunk.toml` またはビルド時に以下のような設定が必要になります。
```toml
[build]
public_url = "/tangocho/"
```
または
```bash
trunk build --release --public-url /tangocho/
```
現在は `tangocho-trial` リポジトリ名に合わせて設定されています。
```toml
[build]
public_url = "/tangocho-trial/"
```
または
```bash
trunk build --release --public-url /tangocho-trial/
```
GitHub Pages の URL が `https://<user>.github.io/<repo>/` の形式になるため、この `/repo/` 部分を `public_url` に指定しないと、JS や WASM ファイルの読み込みが 404 になります。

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
