import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import {
  Alert02Icon,
  CheckmarkCircle02Icon,
  FileTextIcon,
  Loading03Icon,
  XIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { Api, ContentType } from "@/api/Api";
import { FileDropzone } from "@/components/file-dropzone";
import {
  Attachment,
  AttachmentAction,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentMedia,
  AttachmentTitle,
} from "@/components/ui/attachment";
import { Button } from "@/components/ui/button";

type UploadItem = {
  id: number;
  file: File;
  status: "idle" | "uploading" | "done" | "error";
  error?: string;
};

// The backend uses axum's default 2 MB request limit; leave room for the
// multipart headers.
const MAX_FILE_SIZE = 2 * 1024 * 1024 - 1024;

let nextId = 0;

const toUploadItem = (file: File): UploadItem => {
  const error = !file.name.toLowerCase().endsWith(".zip")
    ? "Only .zip files can be imported"
    : file.size > MAX_FILE_SIZE
      ? "File is larger than 2 MB"
      : undefined;
  return { id: nextId++, file, status: error ? "error" : "idle", error };
};

const formatSize = (bytes: number) =>
  bytes < 1024 * 1024
    ? `${Math.ceil(bytes / 1024)} KB`
    : `${(bytes / (1024 * 1024)).toFixed(1)} MB`;

const describe = ({ file, status, error }: UploadItem) => {
  if (status === "error") return error;
  if (status === "uploading") return "Importing…";
  if (status === "done") return "Imported";
  return `ZIP · ${formatSize(file.size)}`;
};

const statusIcons = {
  idle: FileTextIcon,
  uploading: Loading03Icon,
  done: CheckmarkCircle02Icon,
  error: Alert02Icon,
};

export const BulkUploadPage = () => {
  const queryClient = useQueryClient();
  const [items, setItems] = useState<UploadItem[]>([]);
  const pending = items.filter((item) => item.status === "idle");

  const updateItem = (id: number, changes: Partial<UploadItem>) =>
    setItems((prev) =>
      prev.map((item) => (item.id === id ? { ...item, ...changes } : item)),
    );

  const { mutate, isPending } = useMutation({
    mutationFn: async (toImport: UploadItem[]) => {
      const api = new Api();
      for (const { id, file } of toImport) {
        updateItem(id, { status: "uploading" });
        try {
          // The generated bulkImportNotes() has no body parameter, because the
          // OpenAPI spec doesn't describe the multipart body.
          await api.request<void>({
            path: "/notes/import",
            method: "POST",
            body: { file },
            type: ContentType.FormData,
          });
          updateItem(id, { status: "done" });
        } catch (e) {
          updateItem(id, {
            status: "error",
            error:
              e instanceof Response && e.status === 400
                ? "Import failed. Check it's a valid zip of text files"
                : "Import failed. There was a problem with the server",
          });
        }
      }
    },
    // A failed import can still have created some notes, so always refresh.
    onSettled: () => queryClient.invalidateQueries({ queryKey: ["notes"] }),
  });

  return (
    <div
      className="h-full w-full flex-1 overflow-y-auto bg-background px-6 py-8"
      // Stops the browser from opening a file dropped outside the dropzone.
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => e.preventDefault()}
    >
      <div className="mx-auto flex w-full max-w-2xl flex-col gap-6">
        <div className="flex flex-col gap-2">
          <h1 className="font-heading text-2xl font-medium">Import notes</h1>
          <p className="text-sm text-muted-foreground">
            Upload zip archives of text or Markdown files. Each file becomes a
            note.
          </p>
        </div>

        <FileDropzone
          accept=".zip,.md"
          title="Drag and drop zip or markdown files here"
          description="or click to browse · up to 2 MB each"
          onFiles={(files) =>
            setItems((prev) => [...prev, ...files.map(toUploadItem)])
          }
        />

        {items.length > 0 && (
          <>
            <ul className="flex flex-col gap-2" aria-live="polite">
              {items.map((item) => (
                <li key={item.id}>
                  <Attachment
                    state={item.status}
                    className="w-full flex-nowrap"
                  >
                    <AttachmentMedia>
                      <HugeiconsIcon
                        icon={statusIcons[item.status]}
                        strokeWidth={1.5}
                        className={
                          item.status === "uploading"
                            ? "animate-spin"
                            : undefined
                        }
                        aria-hidden="true"
                      />
                    </AttachmentMedia>
                    <AttachmentContent>
                      <AttachmentTitle>{item.file.name}</AttachmentTitle>
                      <AttachmentDescription>
                        {describe(item)}
                      </AttachmentDescription>
                    </AttachmentContent>
                    <AttachmentActions className="pr-2">
                      <AttachmentAction
                        aria-label={`Remove ${item.file.name}`}
                        disabled={isPending}
                        onClick={() =>
                          setItems((prev) =>
                            prev.filter(({ id }) => id !== item.id),
                          )
                        }
                      >
                        <HugeiconsIcon icon={XIcon} strokeWidth={1.5} />
                      </AttachmentAction>
                    </AttachmentActions>
                  </Attachment>
                </li>
              ))}
            </ul>
            <Button
              className="self-end"
              disabled={isPending || pending.length === 0}
              onClick={() => mutate(pending)}
            >
              {isPending
                ? "Importing…"
                : pending.length > 0
                  ? `Import ${pending.length} ${pending.length === 1 ? "file" : "files"}`
                  : "Import"}
            </Button>
          </>
        )}
      </div>
    </div>
  );
};
