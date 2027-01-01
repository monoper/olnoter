import { useRef, useState, type DragEvent } from "react";
import { Upload01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "cn";

type FileDropzoneProps = {
  /** Called with every chosen or dropped file. Drops ignore `accept`, so validate here. */
  onFiles: (files: File[]) => void;
  title: string;
  description?: string;
  accept?: string;
  multiple?: boolean;
  className?: string;
};

export const FileDropzone = ({
  onFiles,
  title,
  description,
  accept,
  multiple = true,
  className,
}: FileDropzoneProps) => {
  const inputRef = useRef<HTMLInputElement>(null);
  const [isDragging, setIsDragging] = useState(false);

  const handleFiles = (fileList: FileList | null) => {
    const files = Array.from(fileList ?? []);
    if (files.length > 0) onFiles(multiple ? files : files.slice(0, 1));
  };

  const handleDragOver = (e: DragEvent) => {
    e.preventDefault();
    if (e.dataTransfer.types.includes("Files")) setIsDragging(true);
  };

  const handleDragLeave = (e: DragEvent) => {
    // Moving onto a child also fires dragleave, so only react to real exits.
    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) {
      setIsDragging(false);
    }
  };

  const handleDrop = (e: DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    handleFiles(e.dataTransfer.files);
  };

  return (
    <>
      <button
        type="button"
        onClick={() => inputRef.current?.click()}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        className={cn(
          "flex w-full cursor-pointer flex-col items-center justify-center gap-4 rounded-2xl border-2 border-dashed px-6 py-12 text-center transition-colors outline-none hover:bg-muted/50 focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
          isDragging && "border-primary bg-primary/5 hover:bg-primary/5",
          className,
        )}
      >
        <span
          className={cn(
            "flex size-14 items-center justify-center rounded-2xl bg-muted text-muted-foreground transition-colors",
            isDragging && "bg-primary/10 text-primary",
          )}
        >
          <HugeiconsIcon
            icon={Upload01Icon}
            size={28}
            strokeWidth={1.5}
            aria-hidden="true"
          />
        </span>
        <span className="flex flex-col gap-1">
          <span className="font-medium text-foreground">{title}</span>
          {description && (
            <span className="text-sm text-muted-foreground">{description}</span>
          )}
        </span>
      </button>
      <input
        ref={inputRef}
        type="file"
        className="hidden"
        accept={accept}
        multiple={multiple}
        onChange={(e) => {
          handleFiles(e.target.files);
          // Lets the same file be picked again after it is removed.
          e.target.value = "";
        }}
      />
    </>
  );
};
