import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

// The start of the app - a placeholder until the first feature screen takes its place
export const Route = createFileRoute("/")({
  component: Start,
});

function Start() {
  const { t } = useTranslation();
  return (
    <main className="flex h-full items-center justify-center">
      <h1 className="text-2xl">{t("app_name")}</h1>
    </main>
  );
}
