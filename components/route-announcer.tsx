import { useRouter } from "@tanstack/react-router";
import { useEffect, useState } from "react";

/** Reads the new page's title to screen readers, since no document loads to do it. */
export function RouteAnnouncer() {
  const router = useRouter();
  const [title, setTitle] = useState("");

  useEffect(
    () =>
      router.subscribe("onRendered", ({ fromLocation, pathChanged }) => {
        if (fromLocation && pathChanged) setTitle(document.title);
      }),
    [router],
  );

  return (
    <p role="alert" aria-live="assertive" className="sr-only">
      {title}
    </p>
  );
}
