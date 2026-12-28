import { createFileRoute } from "@tanstack/react-router";
import { getStats } from "@/lib/stats";

export const Route = createFileRoute("/api/stats")({
  server: { handlers: { GET: async () => Response.json(await getStats()) } },
});
