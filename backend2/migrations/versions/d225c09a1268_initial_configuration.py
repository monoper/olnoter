"""Initial Configuration

Revision ID: d225c09a1268
Revises: 
Create Date: 2026-08-27 22:31:55.783336

"""
from typing import Sequence, Union

from alembic import op
import sqlalchemy as sa


# revision identifiers, used by Alembic.
revision: str = 'd225c09a1268'
down_revision: Union[str, Sequence[str], None] = None
branch_labels: Union[str, Sequence[str], None] = None
depends_on: Union[str, Sequence[str], None] = None


def upgrade() -> None:
    """Upgrade schema."""
    op.execute("""
CREATE EXTENSION IF NOT EXISTS pg_textsearch;
CREATE EXTENSION IF NOT EXISTS vector;         -- For dense vector embeddings
CREATE EXTENSION IF NOT EXISTS "uuid-ossp"; 

CREATE TABLE notes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    title TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE note_chunks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    note_id UUID NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    chunk_index INT NOT NULL,                   -- Order of the chunk in the original doc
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

-- 3. Composite metadata filter index
-- Crucial if you scope searches down by document or tenant before running vectors
CREATE INDEX idx_chunks_doc_index ON note_chunks(note_id, chunk_index);
    """)
    pass
    
"""
Sample query to use with the above
WITH vectory_search AS (
    SELECT id, ROW_NUMBER() OVER (ORDER BY embedding <=> :query_embedding) as rank
    FROM note_chunks
    ORDER BY embedding <=> :query_embedding
    LIMIT 50
),
bm25_search AS (
    SELECT id, ROW_NUMBER() OVER (ORDER BY ts_rank_bm25(fts_tokens, to_tsquery('english', :query_text)) DESC) as rank
    FROM note_chunks
    WHERE fts_tokens @@ to_tsquery('english', :query_text)
    LIMIT 50
)
SELECT 
    c.id,
    c.content,
    -- Reciprocal Rank Fusion (RRF) Formula (k=60 smoothing constant)
    COALESCE(1.0 / (60.0 + s.rank), 0.0) + COALESCE(1.0 / (60.0 + k.rank), 0.0) AS rrf_score
FROM note_chunks c
LEFT JOIN semantic_search s ON c.id = s.id
LEFT JOIN keyword_search k ON c.id = k.id
WHERE s.id IS NOT NULL OR k.id IS NOT NULL
ORDER BY rrf_score DESC
LIMIT :limit_count;
"""

def downgrade() -> None:
    """Downgrade schema."""
    pass
