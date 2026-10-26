from dataclasses import dataclass

@dataclass
class Note:
    id: uuid.UUID
    title: str
    created_at: datetime
    updated_at: datetime