import { createFileRoute } from "@tanstack/react-router";

import { Workspace } from "@/app/shell/Workspace";

// The start of the app: the card and the tree of the open sync
export const Route = createFileRoute("/")({
  component: Workspace,
});
