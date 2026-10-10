CREATE EXTENSION IF NOT EXISTS pg_textsearch;
CREATE EXTENSION IF NOT EXISTS vector;         -- For dense vector embeddings
CREATE EXTENSION IF NOT EXISTS "uuid-ossp"; 

CREATE TABLE notes (
    id UUID PRIMARY KEY,
    title TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE note_chunks (
    id UUID PRIMARY KEY,
    note_id UUID NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    chunk_index INT NOT NULL CHECK (chunk_index >= 0),                   -- Order of the chunk in the original doc
    content TEXT NOT NULL,                      -- The actual text passed to the LLM
    content_hash VARCHAR(64) NOT NULL,          -- SHA-256 hash to skip redundant embedding updates
    
    -- Hybrid Search Columns --
    -- 1. Semantic: Change 1536 to match your model (e.g., 3072 for text-embedding-3-large)
    embedding vector(1536), 
    
    -- 2. Keyword: Auto-generated from the content for Full-Text Search (FTS)
    fts_tokens tsvector GENERATED ALWAYS AS (to_tsvector('english', content)) STORED,
    
    -- Constraints to prevent duplicate chunking passes
    UNIQUE(note_id, chunk_index)
);

-- 1. Full-Text Search Index (Lexical Leg)
-- GIN (Generalized Inverted Index) makes keyword searches highly performant
CREATE INDEX idx_chunks_fts ON note_chunks USING gin(fts_tokens);

-- 2. Vector Index (Semantic Leg)
-- For pgvector, an HNSW index using cosine distance is standard for RAG
CREATE INDEX idx_chunks_embedding_hnsw 
ON note_chunks USING hnsw (embedding vector_cosine_ops);

CREATE INDEX idx_docs_bm25 
ON note_chunks USING bm25(content) WITH (text_config='english');
-- 3. Composite metadata filter index
-- Crucial if you scope searches down by document or tenant before running vectors
CREATE INDEX idx_chunks_doc_index ON note_chunks(note_id, chunk_index);