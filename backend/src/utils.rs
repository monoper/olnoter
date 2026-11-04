use serde::{Deserialize, Serialize};
use sha256::digest;
use uuid::Uuid;

#[derive(Debug, Deserialize, Default)]
pub struct Pagination {
    pub limit: Option<usize>,
    pub last_id: Option<Uuid>,
}

#[derive(Serialize, Debug)]
pub struct ContentChunks {
    pub idx: usize,
    pub id: Uuid,
    pub chunk: String,
    pub hash: String,
}

pub fn basic_text_chunk_splitter(content: &str, chunk_length: usize) -> Vec<ContentChunks> {
    let mut chunks: Vec<ContentChunks> = Vec::new();

    let length: usize = content.len();
    let mut curr_pos: usize = 0;
    let mut end: usize = if chunk_length > length {
        length
    } else {
        chunk_length
    };

    let mut idx = 0;

    while curr_pos < length {
        let chunk = content[curr_pos..end].to_string();
        let hash = digest(&chunk);

        chunks.push(ContentChunks {
            idx: idx,
            id: Uuid::now_v7(),
            chunk: chunk,
            hash: hash,
        });
        curr_pos = end;
        end = if length - curr_pos > chunk_length {
            end + chunk_length
        } else {
            end + (length - curr_pos)
        };
        idx += 1;
    }

    chunks
}
