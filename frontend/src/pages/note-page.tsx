import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import "./note-page.css";
import { useCallback, useEffect, useRef, useState } from "react";
import { debounce } from "lodash-es";
import { useParams } from "react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Api } from "@/api/Api";
import { GenericError } from "@/components/generic-error";
import {
  abandonDraft,
  clearDraft,
  recoverDraft,
  writeDraft,
} from "@/lib/note-drafts";

// Tells other tabs in this browser that a note was saved, or that a tab closed
// with unsaved text.
const notesChannel = new BroadcastChannel("notes");

export const NotePage = () => {
  const { noteId } = useParams();

  const query = useQuery({
    enabled: !!noteId,
    queryKey: ["notes", noteId],
    queryFn: async () => {
      const api = new Api();
      const note = (await api.notes.getNote(noteId!)).data;

      const content = note.chunks.map((c) => c.content).join("");
      return {
        title: note.title,
        content,
        draft: recoverDraft(noteId!, content),
      };
    },
  });

  if (
    !noteId ||
    (!query.isPending && (query.data == undefined || query.data === null))
  ) {
    return (
      <GenericError
        title="We couldn't load this note"
        description="It may have been deleted, or there was a problem reaching the server."
        onRetry={noteId ? () => query.refetch() : undefined}
        isRetrying={query.isFetching}
      />
    );
  }
  console.log(query.data);
  if (query.isPending) {
    return <div>Loading</div>;
  }
  return (
    <Tiptap
      id={noteId}
      key={noteId}
      title={query.data?.title ?? ""}
      content={query.data!.content}
      draft={query.data!.draft}
    />
  );
};
type TipTapProps = {
  title: string;
  content: string;
  /** Unsaved text recovered from a closed tab. */
  draft?: string;
  id: string;
};
const Tiptap = ({ title, content, draft, id }: TipTapProps) => {
  const [savedContent, setSavedContent] = useState(content);

  // Counts local edits, so we can tell whether everything typed has been saved.
  const editCount = useRef(0);
  const savedEditCount = useRef(0);
  const syncedContent = useRef(content);
  // The last text the server confirmed, and the last text sent to it.
  const confirmedBody = useRef(content);
  const sentBody = useRef(content);

  const queryClient = useQueryClient();

  const { mutate } = useMutation({
    mutationFn: async (newPost: {
      title: string;
      body: string;
      editCount: number;
    }) => {
      const api = new Api();

      const note = {
        title: newPost.title,
        content: newPost.body,
      };

      const size = new Blob([JSON.stringify(note)]).size;

      await api.notes.updateNote(id, note, {
        keepalive: size < 60_000,
      });
    },
    // Update the cache straight away, so that reopening the note shows this text
    // instead of the version from before the save.
    onMutate: ({ title, body }) => {
      sentBody.current = body;
      queryClient.setQueryData(["notes", id], { title, content: body });
    },
    onSuccess: (_, saved) => {
      savedEditCount.current = Math.max(
        savedEditCount.current,
        saved.editCount,
      );
      confirmedBody.current = saved.body;
      clearDraft(id, saved.body);
      notesChannel.postMessage("saved");
      return Promise.all([
        queryClient.invalidateQueries({ queryKey: ["notes"] }),
        queryClient.invalidateQueries({ queryKey: ["notes", id] }),
      ]);
    },
  });
  const debouncedSave = useCallback(
    debounce((markdown) => {
      setSavedContent(markdown);

      const firstLine = markdown.split("\n")[0];
      console.log();
      mutate({
        title:
          firstLine.length > 0 ? firstLine.replace(/^#+\s*/, "").trim() : title,
        body: markdown,
        editCount: editCount.current,
      });
    }, 1000), // Waits for 1 second of no typing before running
    [],
  );

  useEffect(() => {
    const handleVisibilityChange = () => {
      if (document.visibilityState === "hidden") {
        debouncedSave.flush();
      }
    };
    const handlePageHide = () => {
      debouncedSave.flush();
      // This tab may be gone before the save finishes, so let others recover it.
      if (abandonDraft(id)) notesChannel.postMessage("closed");
    };

    document.addEventListener("visibilitychange", handleVisibilityChange);
    window.addEventListener("pagehide", handlePageHide);
    return () => {
      debouncedSave.flush();
      abandonDraft(id);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      window.removeEventListener("pagehide", handlePageHide);
    };
  }, [debouncedSave, id]);
  const editor = useEditor({
    extensions: [StarterKit, Markdown],
    contentType: "markdown",
    editorProps: {
      attributes: {
        class:
          "prose max-w-none focus:outline-none h-full overflow-y-auto px-6 py-8",
      },
    },
    onUpdate: ({ editor }) => {
      editCount.current++;
      const markdown = editor.getMarkdown();
      writeDraft(id, markdown, [confirmedBody.current, sentBody.current]);
      debouncedSave(markdown);
    },
    content: savedContent,
  });

  useEffect(() => {
    const handleSaved = () => {
      queryClient.invalidateQueries({ queryKey: ["notes", id] });
    };
    notesChannel.addEventListener("message", handleSaved);
    return () => notesChannel.removeEventListener("message", handleSaved);
  }, [queryClient]);

  // Show changes made elsewhere, unless this tab has edits that aren't saved.
  useEffect(() => {
    if (!editor || content === syncedContent.current) return;
    if (editCount.current !== savedEditCount.current) return;
    syncedContent.current = content;
    confirmedBody.current = content;
    if (content === editor.getMarkdown()) return;
    editor.commands.setContent(content, {
      contentType: "markdown",
      emitUpdate: false,
    });
  }, [content, editor]);

  // Restore text from a closed tab. This counts as an edit, so it gets saved.
  useEffect(() => {
    if (!editor || draft === undefined) return;
    if (editCount.current !== savedEditCount.current) return;
    editor.commands.setContent(draft, { contentType: "markdown" });
  }, [draft, editor]);

  return (
    <div className="flex flex-col h-dvh w-full overflow-hidden bg-white">
      <EditorContent editor={editor} className="flex-1 min-h-0 h-full" />
    </div>
  );
};
