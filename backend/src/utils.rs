use serde::{Deserialize, Serialize};
use sha256::digest;
use text_splitter::{ChunkConfig, TextSplitter};
use tokenizers::Tokenizer;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::AppError;

#[derive(Debug, Deserialize, Default, IntoParams)]
pub struct Pagination {
    pub limit: Option<usize>,
    pub last_id: Option<Uuid>,
}

#[derive(Serialize, Debug)]
pub struct ContentChunks<'a> {
    pub idx: usize,
    pub id: Uuid,
    pub chunk: &'a str,
    pub hash: String,
}

pub fn chunk_content<'a>(
    content: &'a str,
    chunk_length: usize,
) -> Result<Vec<ContentChunks<'a>>, AppError> {
    let mut tokenizer = Tokenizer::from_pretrained("bert-base-cased", None)?;
    tokenizer.with_truncation(None)?;

    let config = ChunkConfig::new(chunk_length)
        .with_sizer(tokenizer)
        .with_trim(false);
    let chunk_splitter = TextSplitter::new(config);

    let chunks = chunk_splitter
        .chunks(content)
        .enumerate()
        .map(|(idx, chunk)| ContentChunks {
            idx: idx,
            id: Uuid::now_v7(),
            chunk: &chunk,
            hash: digest(chunk),
        })
        .collect();

    Ok(chunks)
}
