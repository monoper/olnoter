import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import "./note-page.css";
import { useCallback, useState } from "react";
import { debounce, first } from "lodash-es";
import { useParams } from "react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Api } from "@/api/Api";
import { GenericError } from "@/components/generic-error";
import { NoteDoneIcon } from "@hugeicons/core-free-icons";

export const NotePage = () => {
  const { noteId } = useParams();
  if (!noteId) {
    return <GenericError />;
  }

  const queryClient = useQueryClient();
  const query = useQuery({
    queryKey: ["notes", noteId],
    queryFn: async () => {
      const api = new Api();
      const note = (await api.notes.getNote(noteId!)).data;

      return {
        title: note.title,
        content: note.chunks.map((c) => c.content).join(""),
      };
    },
  });

  const { mutate, isPending } = useMutation({
    mutationFn: async (newPost: { title: string; body: string }) => {
      const api = new Api();

      const response = await api.notes.createNote({
        title: newPost.title,
        content: newPost.body,
      });
      if (!response.ok) throw new Error("Failed to create post");
      return response.json();
    },
    onSuccess: () => {
      // Invalidate and refetch queries to update the UI
      queryClient.invalidateQueries({ queryKey: ["notes"] });
    },
  });

  if (!query.isPending && (query.data == undefined || query.data === null)) {
    return <GenericError />;
  }
  console.log(query.data);
  if (query.isPending) {
    return <div>Loading</div>;
  }
  return (
    <Tiptap
      id={noteId}
      title={query.data?.title ?? ""}
      content={query.data!.content}
    />
  );
};
type TipTapProps = {
  title: string;
  content: string;
  id: string;
};
const Tiptap = ({ title, content, id }: TipTapProps) => {
  const [savedContent, setSavedContent] = useState(content);

  const queryClient = useQueryClient();

  const { mutate, isPending } = useMutation({
    mutationFn: async (newPost: { title: string; body: string }) => {
      const api = new Api();

      const response = await api.notes.updateNote(id, {
        title: newPost.title,
        content: newPost.body,
      });
      if (!response.ok) throw new Error("Failed to create post");
      return response.json();
    },
    onSuccess: () => {
      // Invalidate and refetch queries to update the UI
      queryClient.invalidateQueries({ queryKey: ["notes"] });
    },
  });
  const debouncedSave = useCallback(
    debounce((markdown) => {
      setSavedContent(markdown);

      const firstLine = markdown.split("\n")[0];

      mutate({
        title: firstLine.length > 0 ? firstLine.replace("#", "").trim() : title,
        body: markdown,
      });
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
    content: savedContent,
  });

  return (
    <div className="flex flex-col h-dvh w-full overflow-hidden bg-white">
      <EditorContent editor={editor} className="flex-1 min-h-0 h-full" />
    </div>
  );
};
