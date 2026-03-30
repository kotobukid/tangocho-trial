# 単語帳PWAアプリ 設計まとめ

> 会話ログより整理（2026年3月）

---

## コンセプト

- 誰でも問題セットを作れるオンライン単語帳（原則公開）
- 一問一答・選択肢・穴埋めに対応したEラーニングシステム
- 統計機能（個人・グループ・全体）
- PWA対応（スマホでも快適に）

---

## 技術スタック

| レイヤー | 技術 | 備考 |
|---|---|---|
| フロントエンド | Leptos 0.7 + WASM (CSR/SPA) | SSRは使わない縛り |
| ホスティング | GitHub Pages | 静的ファイルのみ |
| ビルド | trunk + wasm-opt | サイズ最適化 |
| バックエンド | Axum | REST API |
| DB | PostgreSQL + pgvector | 類似問題検索・推薦 |
| 認証 | JWT（Cookie or Authorizationヘッダー） | APIキーは後回し |
| インフラ | VPS / Podman (pgvector:pg16) | .env による一元管理 |

### フロントエンドの依存クレート（参考）

```toml
leptos = { version = "0.7", features = ["csr"] }
leptos_router = { version = "0.7" }
web-sys = { version = "0.3", features = [...] }  # Fetch API直叩き or gloo-net に切り替え検討
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
```

> `gloo-net` を使うとFetch周りのボイラープレートを大幅に削減できる

### WASM最適化

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
```

単語帳規模なら最終バンドルは **200〜400KB** 程度に収まる見込み。

---

## アーキテクチャ概要

```
GitHub Pages（Leptos WASM SPA）
        ↕ REST/JSON (CORS)
VPS: Axum API
        ↕ sqlx
PostgreSQL + pgvector
```

### CORS設定のポイント

```rust
let cors = CorsLayer::new()
    .allow_origin("https://your-name.github.io".parse::<HeaderValue>()?)
    .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
    .allow_headers([AUTHORIZATION, CONTENT_TYPE])
    .allow_credentials(true); // Cookieを使う場合
```

- `allow_credentials(true)` の場合、`allow_origin(Any)` は使用不可
- ローカル開発用オリジンは環境変数で切り替える
- JWTをAuthorizationヘッダーで送る方式のほうがCookieより簡単

---

## データモデル

### テーブル一覧

```
ユーザー
グループ
ユーザー-グループ（リレーション）

問題セット
ユーザー-問題セット（ブックマーク等）
グループ-問題セット（グループ内公開）

問題（親テーブル）
問題_選択肢（4択 / ○✕ 兼用）
問題_穴埋め（穴埋め専用）
問題ベクトル（pgvector、別テーブルに分離）

回答セッション（一時インスタンス）
セッション問題（ランダマイズ済み）

回答ログ（統計用・永続）

APIキー（将来用・後回し）
```

---

### 問題の多態性（別テーブル方式：検証済み）

```sql
-- 親テーブル（共通部分）: questions
  id             UUID    PK
  question_type  ENUM    ('multiple_choice', 'true_false', 'fill_in_blank')
  text           TEXT
  explanation    TEXT
  created_at / updated_at

-- 4択 / ○✕ 兼用: question_choices
  question_id    UUID    PK & FK (1対1)
  choice_a / b / c / d   TEXT
  correct_choice CHAR(1) ('A'〜'D')

-- 穴埋め専用: question_fill_in_blanks
  id             UUID    PK
  question_id    UUID    FK (1対多)
  blank_identifier TEXT  -- {{1}} など
  correct_answer TEXT
  display_order  INT
```

Rust 側では `serde(flatten)` を用いて、`QuestionContent` enum を `Question` 構造体にフラットに埋め込むことで、API レスポンスを統一しています（`lab-db-sqlx` にて検証済み）。

### APIレスポンスのイメージ（混在リスト）

```json
[
  {
    "id": "uuid-1",
    "type": "multiple_choice",
    "question": "日本の首都は？",
    "choices": ["東京", "大阪", "京都", "福岡"],
    "answer": 0
  },
  {
    "id": "uuid-2",
    "type": "true_false",
    "question": "東京は日本の首都である",
    "answer": true
  },
  {
    "id": "uuid-3",
    "type": "fill_in_blank",
    "question": "{{1}}は日本の首都である",
    "blanks": [{"id": 1, "answer": "東京"}]
  }
]
```

フロントエンドでは `type` を見て3種類のコンポーネントを切り替えるだけ。○✕は4択の選択肢2つ版なので、コンポーネントはほぼ使い回せる。

---

### 問題ベクトル（pgvector）

```sql
問題ベクトル
  問題ID    PK & FK
  ベクトル  VECTOR(1536)
  モデル名  TEXT    -- 例: text-embedding-3-small
  生成日時  TIMESTAMPTZ
```

用途：類似問題の検索・推薦。本体テーブルと分離することで更新・再生成が容易。

---

### 回答セッション（一時インスタンス）

```sql
回答セッション
  id          UUID
  ユーザーID  FK
  問題セットID FK
  作成日時    TIMESTAMPTZ
  有効期限    TIMESTAMPTZ   -- 作成日時 + 24h
  状態        ENUM('in_progress', 'completed', 'expired')

セッション問題
  id          UUID
  セッションID FK
  問題ID       FK
  表示順       INT    -- ランダマイズ済み
  回答済みか   BOOL
  回答内容     JSONB
  回答時刻     TIMESTAMPTZ
```

#### 期限切れレコードの削除

```sql
-- pg_cronを使う場合（毎時0分）
SELECT cron.schedule('0 * * * *', $$
  DELETE FROM セッション問題
  WHERE セッションID IN (
    SELECT id FROM 回答セッション WHERE 有効期限 < NOW()
  );
  DELETE FROM 回答セッション WHERE 有効期限 < NOW();
$$);
```

pg_cronが使えない場合は `tokio::spawn` + `sleep` でバックグラウンドタスクとして実装。

---

### 回答ログ（統計用・永続）

```sql
回答ログ
  id          UUID
  ユーザーID  FK
  問題ID      FK
  正解か否か  BOOL
  回答内容    JSONB
  回答時刻    TIMESTAMPTZ
  所要時間    INT    -- ミリ秒
```

集計できる統計：
- 個人の正答率・苦手問題
- 問題ごとの難易度（全体正答率）
- グループの進捗

---

### カテゴリー

スラッシュ区切りの文字列で管理（テーブル階層なし）：

```sql
問題セット
  ...
  カテゴリー  TEXT   -- 例: "言語/英語/TOEIC"
```

検索は `LIKE '言語/英語%'` で前方一致。シンプルで十分。

---

## PWA実装方針

### 構成要素

```
1. Web App Manifest（manifest.json）
   └ アイコン、アプリ名、テーマカラー、表示モードなど

2. Service Worker（sw.js）
   └ ネットワークリクエストの横取り・キャッシュ戦略

3. HTTPS
   └ GitHub PagesはデフォルトHTTPSなので自動クリア
```

### キャッシュ戦略

| リソース | 戦略 | 理由 |
|---|---|---|
| WASM・JS・CSS | Cache First (Precache) | 更新頻度低、オフライン必須 |
| 問題セット一覧 | Network First | 新着が反映されてほしい |
| 問題の中身（回答用） | Stale While Revalidate | 即座に表示しつつバックグラウンド更新。オフライン時の表示崩れを防ぐ |
| 回答ログのPOST | Background Sync | オフライン時に一時保存→復帰後に送信 |

### Workboxによる自動化

素のService Workerは**バージョン管理が地獄**（キャッシュ名を手動で変える、ファイルリストを全列挙するなど）。Workboxを使うとビルド時に自動解決できる。

`lab-pwa-workbox` クレートでの検証により、以下の構成が安定して動作することが確認された：
1. **Trunk + Workbox CLI**: `Trunk.toml` の `post_build` フックで `injectManifest` を実行。
2. **CDN版ライブラリ**: `sw.js` 内で `importScripts` を使用して Workbox を読み込む（ESモジュールの評価エラー回避）。
3. **安全なコンテキスト**: スマホ検証時は `adb` による Port Forwarding を利用し、`localhost` としてアクセスする。

```javascript
// sw.js（検証済み構成）
importScripts('https://storage.googleapis.com/workbox-cdn/releases/7.0.0/workbox-sw.js');
const { precacheAndRoute } = workbox.precaching;
const { registerRoute } = workbox.routing;
const { NetworkFirst } = workbox.strategies;

// trunkビルド時にファイルリスト＋ハッシュを自動注入
precacheAndRoute(self.__WB_MANIFEST || []);

// APIはNetwork First
registerRoute(
  ({ url }) => url.pathname.startsWith('/api/'),
  new NetworkFirst()
);
```

`trunk serve` 時には `dist/sw.js` がクリーンアップで消える可能性があるため、開発時は `trunk build` + 手動 `injectManifest` + 別途サーバー（Python等）でのホストが確実。

### プッシュ通知

Web Push APIでスマホ・ブラウザへの通知が可能。**アプリを開いていない状態でも届く。**

```
仕組み：
1. ユーザーが通知を許可
2. ブラウザがPushサービス（FCM等）にサブスクライブ
   → endpointURLとキーが返ってくる
3. endpoint情報をAxumに送って保存
4. Axumのバックグラウンドタスクがweb-pushクレートで送信
5. ユーザーのデバイスに通知が届く
```

活用シーン：
- 「セッションの有効期限まで1時間です」（回答セッションの期限通知）
- 「今日まだ学習していません」（学習リマインダー）

必要な追加要素：
- VAPID鍵ペアの生成・管理（サーバー側）
- `push_subscriptions` テーブル（ユーザーID + endpointURL + 鍵情報）
- 通知許可リクエストのUI

```sql
-- 追加テーブル
push_subscriptions
  id           UUID
  ユーザーID   FK
  endpoint     TEXT
  p256dh_key   TEXT
  auth_key     TEXT
  作成日時     TIMESTAMPTZ
```

### Background Sync（オフライン回答対応）

```
オフラインで回答 → IndexedDBに一時保存
       ↓ オンライン復帰
Service WorkerがBackground Syncを発火
       ↓
AxumにPOSTして回答ログを記録
```

オフラインでも問題を解けるようにしたい場合に導入。ミニマム実装では後回しでよい。

---

## 認証方針

| | クッキーベース | APIキー |
|---|---|---|
| PWA | ✅ | ✅ |
| 実装コスト | 低 | 中 |
| サードパーティ連携 | ❌ | ✅ |
| 今必要か | ✅ | 後回し |

JWTを `httponly cookie` に入れる方式、またはAuthorizationヘッダーで送る方式を採用。
Cookie方式の場合は `SameSite=None; Secure; HttpOnly` が必須（クロスオリジンのため）。

---

## 未決・今後の検討事項

- [x] trunk + Workboxの統合方法の確定（trunkによるビルド・GitHub Pagesデプロイは検証済み）
- [x] Workbox / Service Worker によるオフライン対応（lab-pwa-workboxにて検証済み）
- [x] IndexedDB / Web Storage を使ったオフラインデータ保存の検証（LocalStorageおよびweb-sysによるIndexedDBの永続化を実証済み）
- [x] PWA インストール要件のクリア（manifest, maskable アイコン, service worker の連携確認済み）
- [x] 問題の多態性（4択・○✕・穴埋め）の実装検証（lab-db-sqlxにて検証済み）
- [x] pgvectorを使った推薦ロジックの基盤検証（lab-db-sqlxにてベクトル検索の動作を確認）
- [ ] APIエンドポイント設計（RESTのルール）
- [ ] 学習ロジック（SRS: 間隔反復）の導入検討
- [ ] Background Syncの導入（オフライン回答対応）
- [x] gloo-net vs web-sys直叩きの最終決定（ボイラープレート削減のため `gloo-net` を優先）
- [ ] APIキー・パーミッション設計（将来）
- [ ] グループ機能の詳細仕様
- [ ] push_subscriptionsテーブルの詳細設計

## ミニマム実装スコープ（Claude Code引き継ぎ用）

Claude Codeへの引き継ぎにあたり、まず動くものを作るための最小スコープを定義する。

### 含める

- Axum APIサーバー（基本的なCRUD）
- PostgreSQLスキーマ（ユーザー・問題セット・問題・回答ログ）: **検証済み**
- 問題種別：4択・穴埋め・○✕の3種: **検証済み**
- pgvector によるベクトル検索の基盤: **検証済み**
- Leptos SPA（CSR）：問題セット一覧・回答画面
- JWT認証（Authorizationヘッダー方式）
- CORS設定
- PWA manifest + Workboxによる基本キャッシュ

### 後回し

- pgvector / 推薦機能
- プッシュ通知
- グループ機能
- Background Sync
- 統計画面
- APIキー
