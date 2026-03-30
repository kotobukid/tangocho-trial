-- pgvector 拡張を有効化
CREATE EXTENSION IF NOT EXISTS vector;

-- 問題種別の ENUM
CREATE TYPE question_type AS ENUM ('multiple_choice', 'true_false', 'fill_in_blank');

-- 親テーブル（共通部分）
CREATE TABLE questions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    question_type question_type NOT NULL,
    text TEXT NOT NULL,
    explanation TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4択 / ○✕ 兼用
CREATE TABLE question_choices (
    question_id UUID PRIMARY KEY REFERENCES questions(id) ON DELETE CASCADE,
    choice_a TEXT NOT NULL,
    choice_b TEXT NOT NULL,
    choice_c TEXT,
    choice_d TEXT,
    correct_choice CHAR(1) NOT NULL CHECK (correct_choice IN ('A', 'B', 'C', 'D'))
);

-- 穴埋め専用
CREATE TABLE question_fill_in_blanks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    blank_identifier TEXT NOT NULL, -- {{1}} など
    correct_answer TEXT NOT NULL,
    display_order INT NOT NULL DEFAULT 0
);

-- 問題ベクトル（pgvector）
CREATE TABLE question_vectors (
    question_id UUID PRIMARY KEY REFERENCES questions(id) ON DELETE CASCADE,
    embedding VECTOR(1536), -- OpenAI Ada-002 / text-embedding-3-small 用
    model_name TEXT NOT NULL
);
