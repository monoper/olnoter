import asyncio
from fastapi import BackgroundTasks, FastAPI, WebSocket, WebSocketDisconnect
from contextlib import asynccontextmanager
from ollama import Client
from pydantic import BaseModel, TypeAdapter
import psycopg
from psycopg.rows import class_row
import os 
import hashlib
import logging
from uuid import UUID
from typing import Any
class UnprocessedNote(BaseModel):
    id: UUID
    content: str

class ProcessedNote(BaseModel):
    id: UUID
    embedding: list[float]

async def generate_embedding(unprocessed_note: UnprocessedNote) -> ProcessedNote:
    print("Processing Notes")
    client = resolve_client()
    embed = client.embed(model="qwen3-embedding:4b",
        input=content,
        dimensions=1536)
    print('asdasd')
    return ProcessedNote(unprocessed_note.id, embed)


async def process_embeddings():
    print("Background worker starting up...")
    try:
        while True:
            # Insert your background processing logic here
            print("Worker doing task in the background...")
            
            with psycopg.connect(os.environ.get("DATABASE_URL")) as conn:
                with conn.cursor(row_factory=class_row(UnprocessedNote)) as cur:
                    tasks = []
                    for record in cur.execute("SELECT id, content FROM note_chunks where embedding is null FOR UPDATE SKIP LOCKED LIMIT 10"):
                        if record.content:
                            embedding_task = asyncio.create_task(generate_embedding(record))
                            tasks.append(embedding_task)

                    await asyncio.gather(*tasks, return_exceptions=True)

            await asyncio.sleep(5) 
    except asyncio.CancelledError:
        print("Background worker clean up and shutdown.")

@asynccontextmanager
async def lifespan(app: FastAPI):    
    worker_task = asyncio.create_task(process_embeddings())
    
    def handle_result(task):
        try:
            task.result()
        except asyncio.CancelledError:
            pass # Task was cancelled normally on shutdown
        except Exception as e:
            print(f"CRITICAL: Background task died with error: {e}")

    worker_task.add_done_callback(handle_result)
    yield  
    
    worker_task.cancel()
    await asyncio.gather(worker_task, return_exceptions=True)

app = FastAPI(lifespan=lifespan)

def resolve_client():
    client = Client(
        host='http://192.168.86.133:11390'
    )
    return client

class PromptRequest(BaseModel):
    prompt: str
    model: str

stream_adapter = TypeAdapter(PromptRequest)

@app.get("/")
def root():
    return {}

@app.get("/models")
def get_models():
    client = resolve_client()
    return client.list()

@app.get("/note")
def get_notes():
    return {}

@app.get("/note/{id}")
def get_note():
    return {}

def text_chunk_splitter(text: str, chunk_char_length: int = 2500): 
    length = len(text)
    curr_pos = 0
    end = chunk_char_length

    chunks = []
    print("In Chunkeer")
    while curr_pos < length:
        print(f"curr_pos: {curr_pos} - length: {length} - end: {end}")
        chunks.append(text[curr_pos:end])
        curr_pos = end
        end = end + chunk_char_length if length - curr_pos > chunk_char_length else end + (length - curr_pos)
    print(len(chunks))
    return chunks

class NewNote(BaseModel):
    title: str
    content: str

# This is too slow on any reasonably sized text.
# This needs to be reworked so that it is all based on websocket consumption
# Events for each CRUD action on a document
# Differential updates on the text itself
# Embeddings need to be handled by a background thread and not by a foreground handler to prevent contention

@app.post("/note/{id}")
def post_note(new_note: NewNote):
    print("Starting")
    chunks = text_chunk_splitter(new_note.content)
    print("Chunked")
    client = resolve_client()
    print("Chunking Done")
    with psycopg.connect(os.environ.get("DATABASE_URL")) as conn:
        with conn.cursor() as cur:
            with conn.transaction():
                cur.execute(
                    "INSERT INTO notes (title) VALUES (%s) RETURNING id;",
                    (new_note.title,)
                )
                new_id = cur.fetchone()[0]

                for idx, val in enumerate(chunks):
                    print("Inserting")
                    cur.execute(
                        "INSERT INTO note_chunks (note_id, chunk_index, content, content_hash) VALUES (%s, %s, %s, %s)",
                        (new_id, idx, val, hashlib.sha256(val.encode('utf-8')).hexdigest())
                    )

    return {}

@app.delete("/note/{id}")
def delete_note(id):
    return {}

@app.put("/note")
def put_note():
    return {}

@app.websocket("/ws/chat")
async def chat(websocket: WebSocket):
    client = resolve_client()
    await websocket.accept()
    try:
        while True:
            # Receive text payload from the client
            raw_event = await websocket.receive_text()
            event: StreamEvent = stream_adapter.validate_json(raw_event)
                
            # Helper generator to keep the sync Ollama calling thread-safe
            def get_ollama_stream():
                return client.generate(model=event.prompt, prompt=user_prompt, stream=True)

            # Run the synchronous generator safely outside the main event loop
            loop = asyncio.get_event_loop()
            stream = await loop.run_in_executor(None, get_ollama_stream)

            # Stream chunks back to the client as they arrive
            for chunk in stream:
                token = chunk['response']
                await websocket.send_text(token)
                
    except WebSocketDisconnect:
        print("Client disconnected cleanly.")
    except Exception as e:
        print(f"Error: {e}")
        try:
            await websocket.send_text(f"\\n[Server Error: {str(e)}]")
        except:
            pass

