import {
  Alert02Icon,
  Home01Icon,
  RefreshIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";

type GenericErrorProps = {
  title?: string;
  description?: string;
  /** Shows a "Try again" button when provided. */
  onRetry?: () => void;
  isRetrying?: boolean;
};

export const GenericError = ({
  title = "Something went wrong",
  description = "An unexpected error occurred. Please try again in a moment.",
  onRetry,
  isRetrying = false,
}: GenericErrorProps) => {
  const navigate = useNavigate();

  return (
    <div className="flex h-full w-full flex-1 flex-col items-center justify-center gap-6 overflow-y-auto bg-background px-6 py-8 text-center">
      <div className="flex size-14 shrink-0 items-center justify-center rounded-2xl bg-destructive/10 text-destructive">
        <HugeiconsIcon
          icon={Alert02Icon}
          size={28}
          strokeWidth={1.5}
          aria-hidden="true"
        />
      </div>
      <div role="alert" className="flex max-w-sm flex-col gap-2">
        <h1 className="font-heading text-2xl font-medium text-foreground">
          {title}
        </h1>
        <p className="text-sm text-balance text-muted-foreground">
          {description}
        </p>
      </div>
      <div className="flex flex-wrap items-center justify-center gap-2">
        {onRetry && (
          <Button onClick={onRetry} disabled={isRetrying}>
            <HugeiconsIcon
              icon={RefreshIcon}
              strokeWidth={1.5}
              data-icon="inline-start"
              className={isRetrying ? "animate-spin" : undefined}
              aria-hidden="true"
            />
            {isRetrying ? "Retrying…" : "Try again"}
          </Button>
        )}
        <Button variant="outline" onClick={() => navigate("/")}>
          <HugeiconsIcon
            icon={Home01Icon}
            strokeWidth={1.5}
            data-icon="inline-start"
            aria-hidden="true"
          />
          Go home
        </Button>
      </div>
    </div>
  );
};
