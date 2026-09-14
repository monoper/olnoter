# Plan

1. Documents to be ingested by API on a timer from the UI
1. DOcuments are persisted with TS vector
1. Query will watch the table for inbound document chunks without an embedding. Worker process to handle embedding generation
1. Searches done via chat will pull the embeddings and pass context to model.

run with `uv run fastapi dev` from the backend directory