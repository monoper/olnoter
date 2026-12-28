ALTER TABLE notes ADD COLUMN parent_note_id UUID NULL,
ADD CONSTRAINT fk_parent_note
    FOREIGN KEY (parent_note_id)
    REFERENCES notes(id)
    ON DELETE CASCADE;

CREATE INDEX idx_notes_parent_id ON notes(parent_note_id);

