import { useRouter, type ErrorComponentProps } from "@tanstack/react-router";
import { useEffect } from "react";
import Link from "@/components/link";
import { reloadForNewDeploy } from "@/lib/new-deploy";

export function ErrorPage({ error, reset }: ErrorComponentProps) {
  const router = useRouter();

  useEffect(() => {
    console.error(error);
    reloadForNewDeploy(error);
  }, [error]);

  function retry() {
    reset();
    void router.invalidate();
  }

  return (
    <main className="flex min-h-0 flex-1 flex-col items-center justify-center gap-6 bg-background px-6 py-16 text-center text-foreground">
      <div className="space-y-3">
        <p className="font-mono text-xs uppercase tracking-[0.25em] text-muted-foreground">
          Something broke
        </p>
        <h1 className="font-display text-4xl tracking-tight">
          An evil error appeared.
        </h1>
        <p className="mx-auto max-w-md text-sm text-muted-foreground">
          Something went wrong while rendering this page. You can try again, or
          head back to safety.
        </p>
      </div>

      <div className="flex flex-wrap items-center justify-center gap-2">
        <button
          type="button"
          onClick={retry}
          className="inline-flex h-9 items-center justify-center bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
        >
          Try again
        </button>
        <Link
          href="/"
          className="inline-flex h-9 items-center justify-center border border-border bg-background px-4 text-sm font-medium text-foreground transition-colors hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
        >
          Go home
        </Link>
      </div>
    </main>
  );
}
