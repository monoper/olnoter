import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import "./note-page.css";
import { useCallback, useState } from "react";
import { debounce } from "lodash-es";
import { useParams } from "react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Api, type GetNoteResult } from "@/api/Api";
import { GenericError } from "@/components/generic-error";

export const NotePage = () => {
  const { noteId } = useParams();

  if (!noteId) {
    return <GenericError />;
  }

  const queryClient = useQueryClient();
  const query = useQuery({
    queryKey: ["documents", noteId],
    queryFn: async () => {
      const api = new Api();
      const document = (await api.notes.getDocument(noteId!)).data;

      return document.chunks.map((c) => c.content).join("");
    },
  });

  const { mutate, isPending } = useMutation({
    mutationFn: async (newPost: { title: string; body: string }) => {
      const response = await fetch("/api/posts", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(newPost),
      });
      if (!response.ok) throw new Error("Failed to create post");
      return response.json();
    },
    onSuccess: () => {
      // Invalidate and refetch queries to update the UI
      queryClient.invalidateQueries({ queryKey: ["posts"] });
    },
  });

  if (!query.data) {
    return <GenericError />;
  }

  return <Tiptap note={query.data!} />;
};
type TipTapProps = {
  note: string;
};
const Tiptap = ({ note }: TipTapProps) => {
  const [savedContent, setSavedContent] = useState("");

  const debouncedSave = useCallback(
    debounce((html) => {
      setSavedContent(html);
      console.log("Saved to state/API:", html);
    }, 1000), // Waits for 1 second of no typing before running
    [],
  );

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
      debouncedSave(editor.getMarkdown());
    },
    content: note,
  });

  return (
    <div className="flex flex-col h-dvh w-full overflow-hidden bg-white">
      <EditorContent editor={editor} className="flex-1 min-h-0 h-full" />
    </div>
  );
};
