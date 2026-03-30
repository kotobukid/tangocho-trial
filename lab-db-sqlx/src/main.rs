use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, Row};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "question_type", rename_all = "snake_case")]
pub enum QuestionType {
    MultipleChoice,
    TrueFalse,
    FillInBlank,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QuestionContent {
    MultipleChoice {
        choices: Vec<String>,
        #[serde(rename = "answer")]
        correct_index: usize, // 0=A, 1=B, 2=C, 3=D
    },
    TrueFalse {
        #[serde(rename = "answer")]
        is_true: bool,
    },
    FillInBlank {
        #[serde(rename = "blanks")]
        blanks: Vec<Blank>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Blank {
    pub id: i32,
    pub answer: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Question {
    pub id: Uuid,
    pub text: String,
    pub explanation: Option<String>,
    #[serde(flatten)]
    pub content: QuestionContent,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // .env ファイルを読み込む
    dotenvy::dotenv().ok();
    
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/tangocho".to_string());
    
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // マイグレーション実行
    sqlx::migrate!("./migrations").run(&pool).await?;

    println!("Migration completed successfully.");

    // データ投入と取得のテスト
    setup_test_data(&pool).await?;
    let questions = fetch_all_questions(&pool).await?;

    println!("\n--- Fetched Questions ---");
    for q in questions {
        let json = serde_json::to_string_pretty(&q)?;
        println!("{}", json);
    }

    // pgvector 検索のテスト
    test_pgvector_search(&pool).await?;

    Ok(())
}

async fn test_pgvector_search(pool: &Pool<Postgres>) -> anyhow::Result<()> {
    println!("\n--- pgvector Search Test ---");

    // テスト用のベクトルデータを挿入
    // text-embedding-3-small (1536次元) の想定だが、テスト用にダミー
    let q_ids = sqlx::query("SELECT id FROM questions").fetch_all(pool).await?;
    
    for (i, row) in q_ids.iter().enumerate() {
        let id: Uuid = row.get("id");
        // ダミーベクトル生成 (i番目の要素を 1.0 にする)
        let mut vector = vec![0.0f32; 1536];
        if i < 1536 { vector[i] = 1.0; }
        
        sqlx::query("INSERT INTO question_vectors (question_id, embedding, model_name) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(vector)
            .bind("test-model")
            .execute(pool)
            .await?;
    }

    println!("Vector data inserted.");

    // 類似検索 (1番目の問題に最も近いものを探す)
    // pgvector の <=> はコサイン距離 (1 - コサイン類似度)
    let search_vector = vec![0.0f32; 1536]; // ダミー
    let mut target_vector = vec![0.0f32; 1536];
    target_vector[0] = 0.9; // 1番目の問題(i=0)に近いベクトル
    
    let results = sqlx::query(
        r#"
        SELECT q.text, (v.embedding <=> $1::vector) as distance
        FROM questions q
        JOIN question_vectors v ON q.id = v.question_id
        ORDER BY distance ASC
        LIMIT 5
        "#
    )
    .bind(target_vector)
    .fetch_all(pool)
    .await?;

    for row in results {
        let text: String = row.get("text");
        let distance: f64 = row.get("distance");
        println!("Distance: {:.4}, Text: {}", distance, text);
    }

    Ok(())
}

async fn setup_test_data(pool: &Pool<Postgres>) -> anyhow::Result<()> {
    // 既存データを削除
    sqlx::query("TRUNCATE TABLE questions CASCADE").execute(pool).await?;

    // 1. 4択問題
    let q1_id = Uuid::new_v4();
    sqlx::query("INSERT INTO questions (id, question_type, text) VALUES ($1, $2, $3)")
        .bind(q1_id)
        .bind(QuestionType::MultipleChoice)
        .bind("日本の首都は？")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO question_choices (question_id, choice_a, choice_b, choice_c, choice_d, correct_choice) 
         VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(q1_id)
        .bind("東京")
        .bind("大阪")
        .bind("京都")
        .bind("福岡")
        .bind("A")
        .execute(pool)
        .await?;

    // 2. ○✕問題
    let q2_id = Uuid::new_v4();
    sqlx::query("INSERT INTO questions (id, question_type, text) VALUES ($1, $2, $3)")
        .bind(q2_id)
        .bind(QuestionType::TrueFalse)
        .bind("東京は日本の首都である")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO question_choices (question_id, choice_a, choice_b, correct_choice) 
         VALUES ($1, $2, $3, $4)")
        .bind(q2_id)
        .bind("○")
        .bind("✕")
        .bind("A")
        .execute(pool)
        .await?;

    // 3. 穴埋め問題
    let q3_id = Uuid::new_v4();
    sqlx::query("INSERT INTO questions (id, question_type, text) VALUES ($1, $2, $3)")
        .bind(q3_id)
        .bind(QuestionType::FillInBlank)
        .bind("{{1}}は日本の首都である")
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO question_fill_in_blanks (question_id, blank_identifier, correct_answer) 
         VALUES ($1, $2, $3)")
        .bind(q3_id)
        .bind("1")
        .bind("東京")
        .execute(pool)
        .await?;

    println!("Test data inserted.");
    Ok(())
}

async fn fetch_all_questions(pool: &Pool<Postgres>) -> anyhow::Result<Vec<Question>> {
    let rows = sqlx::query(
        r#"
        SELECT 
            q.id, q.question_type, q.text, q.explanation,
            c.choice_a, c.choice_b, c.choice_c, c.choice_d, c.correct_choice
        FROM questions q
        LEFT JOIN question_choices c ON q.id = c.question_id
        ORDER BY q.created_at
        "#
    )
    .fetch_all(pool)
    .await?;

    let mut questions = Vec::new();

    for row in rows {
        let id: Uuid = row.get("id");
        let q_type: QuestionType = row.get("question_type");
        let text: String = row.get("text");
        let explanation: Option<String> = row.get("explanation");
        
        let content = match q_type {
            QuestionType::MultipleChoice => {
                let mut choices = vec![
                    row.get::<String, _>("choice_a"),
                    row.get::<String, _>("choice_b"),
                ];
                if let Some(c) = row.get::<Option<String>, _>("choice_c") { if !c.is_empty() { choices.push(c); } }
                if let Some(d) = row.get::<Option<String>, _>("choice_d") { if !d.is_empty() { choices.push(d); } }
                
                let correct_choice: String = row.get("correct_choice");
                let correct_index = match correct_choice.as_str() {
                    "A" => 0,
                    "B" => 1,
                    "C" => 2,
                    "D" => 3,
                    _ => 0,
                };
                QuestionContent::MultipleChoice { choices, correct_index }
            }
            QuestionType::TrueFalse => {
                let correct_choice: String = row.get("correct_choice");
                let is_true = correct_choice == "A";
                QuestionContent::TrueFalse { is_true }
            }
            QuestionType::FillInBlank => {
                let blanks = sqlx::query(
                    "SELECT blank_identifier, correct_answer FROM question_fill_in_blanks WHERE question_id = $1 ORDER BY display_order"
                )
                .bind(id)
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(|b| Blank {
                    id: b.get::<String, _>("blank_identifier").parse::<i32>().unwrap_or(0),
                    answer: b.get("correct_answer"),
                })
                .collect::<Vec<Blank>>();
                QuestionContent::FillInBlank { blanks }
            }
        };

        questions.push(Question {
            id,
            text,
            explanation,
            content,
        });
    }

    Ok(questions)
}
