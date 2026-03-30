# lab-db-sqlx
PostgreSQL と sqlx を使ったデータ操作とモデル化を検証するクレートです。

## 検証内容
- **問題の多態性 (Polymorphism)**: 
    - `enum QuestionContent` と `serde(flatten)` を使用して、異なる構造（4択・○✕・穴埋め）を統一的な `Question` モデルとして扱う実装を検証しました。
    - DB側は親テーブル `questions` と、種別ごとの子テーブル（`question_choices`, `question_fill_in_blanks`）に分割し、`LEFT JOIN` と Rust 側でのマッチングで復元します。
- **pgvector によるベクトル検索**: 
    - `vector` 型（1536次元）を用いたコサイン距離 (`<=>`) による類似検索の基本動作を確認しました。
- **環境設定の一元化**: 
    - `.env` ファイルを使用して、Rust (dotenvy) と Podman (run_pgvector.sh) の両方で DB 接続情報を共有する仕組みを構築しました。

## セットアップと実行
1. プロジェクトルートの `.env` を確認または作成。
2. `run_pgvector.sh` を実行して `pgvector` 入りの PostgreSQL コンテナを起動。
   ```bash
   ./run_pgvector.sh
   ```
3. クレート内で `cargo run` を実行。
   ```bash
   cargo run
   ```

## 検証結果
- [x] sqlx によるマイグレーション（ENUM型、Extension、テーブル生成）
- [x] 多態的なデータの投入と JSON 出力
- [x] pgvector による類似度順の検索
- [x] `.env` からの `DATABASE_URL` 読み込み
