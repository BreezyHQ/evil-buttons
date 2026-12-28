const RELOADED_KEY = "evil-buttons-reloaded-for";

/**
 * After a deploy, a tab that was already open asks for files that are gone.
 * Reloading gets the new ones; once per file, so a file that is really missing
 * doesn't reload forever.
 */
export function reloadForNewDeploy(error: unknown) {
  const message = error instanceof Error ? error.message : "";
  if (!/dynamically imported module|Importing a module script failed|Unable to preload/i.test(message)) return;
  try {
    if (sessionStorage.getItem(RELOADED_KEY) === message) return;
    sessionStorage.setItem(RELOADED_KEY, message);
  } catch {
    return;
  }
  window.location.reload();
}
