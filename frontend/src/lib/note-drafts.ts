// Keeps unsaved note text in localStorage, so it survives a tab closing before
// its last save reaches the server.

type NoteDraft = {
  body: string;
  /** Server versions this draft was written on top of. */
  basedOn: string[];
  updatedAt: number;
  /** The tab that wrote the draft has closed or left the note. */
  abandoned: boolean;
};

// An open tab saves within about a second, so an older draft means its save
// failed or the tab crashed.
const STALE_AFTER_MS = 5000;

const keyFor = (noteId: string) => `note-draft:${noteId}`;

const readDraft = (noteId: string): NoteDraft | null => {
  try {
    return JSON.parse(localStorage.getItem(keyFor(noteId)) ?? "null");
  } catch {
    return null;
  }
};

const storeDraft = (noteId: string, draft: NoteDraft) => {
  try {
    localStorage.setItem(keyFor(noteId), JSON.stringify(draft));
  } catch {
    // Storage is full or blocked. The normal save still runs.
  }
};

export const writeDraft = (noteId: string, body: string, basedOn: string[]) =>
  storeDraft(noteId, {
    body,
    basedOn,
    updatedAt: Date.now(),
    abandoned: false,
  });

/** Lets other tabs recover the draft. Returns false if there isn't one. */
export const abandonDraft = (noteId: string) => {
  const draft = readDraft(noteId);
  if (!draft) return false;
  storeDraft(noteId, { ...draft, abandoned: true });
  return true;
};

/** Removes the draft once its text is saved. Newer text is kept. */
export const clearDraft = (noteId: string, savedBody: string) => {
  if (readDraft(noteId)?.body === savedBody) {
    localStorage.removeItem(keyFor(noteId));
  }
};

/**
 * Returns text that never reached the server, or undefined. A draft is ignored
 * if the note has since been changed elsewhere, so it can't undo newer work.
 */
export const recoverDraft = (noteId: string, serverBody: string) => {
  clearDraft(noteId, serverBody);
  const draft = readDraft(noteId);
  if (!draft?.basedOn.includes(serverBody)) return undefined;
  const isOrphaned =
    draft.abandoned || Date.now() - draft.updatedAt > STALE_AFTER_MS;
  return isOrphaned ? draft.body : undefined;
};
