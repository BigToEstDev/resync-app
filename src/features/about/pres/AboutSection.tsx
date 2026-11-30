import {
  Bug,
  Code,
  Coffee,
  Copy,
  Download,
  EyeOff,
  ExternalLink,
  Globe,
  Mail,
  Scale,
  ShieldCheck,
  type LucideIcon,
} from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";
import { cn } from "@/lib/utils";

import appIcon from "../../../../src-tauri/icons/icon.svg?url";
import { addressShown, versionShown, type AppInfo } from "../domain/AppInfo";
import { AboutProcessor } from "./AboutProcessor";

/**
 * "About" - the last section of the settings: the app and its build, free under GPL-3.0 with the support of
 * the project, the privacy, where to write, the source code. A few cards, not a landing.
 */
export function AboutSection() {
  const { t } = useTranslation(["about", "common"]);
  const { appInfo, links, clipboard, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new AboutProcessor(appInfo, links, clipboard, errorLog),
  );

  if (state.status === "loading") {
    return (
      <div className="grid gap-3" aria-busy>
        <Skeleton className="h-28 w-full rounded-(--radius-section)" />
        <Skeleton className="h-40 w-full rounded-(--radius-section)" />
      </div>
    );
  }

  if (state.status === "failed") {
    return (
      <div className="flex flex-col items-start gap-2 text-sm text-destructive">
        {t("load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  const { info, emailCopied } = state;
  return (
    <div className="flex flex-col gap-3">
      <AppCard info={info} />
      <SupportCard onSupport={() => void processor.openSupport()} />

      <Card rows>
        <div className="flex gap-4 p-4">
          <EyeOff className="mt-0.5 size-5 shrink-0 text-link" />
          <div className="grid gap-1">
            <p className="text-sm font-medium">{t("privacy_title")}</p>
            <p className="text-sm text-muted-foreground">{t("privacy_text")}</p>
          </div>
        </div>
        <Row
          icon={ShieldCheck}
          title={t("privacy_policy")}
          action={ExternalLink}
          onClick={() => void processor.openPrivacyPolicy()}
        />
      </Card>

      <Header>{t("contacts")}</Header>
      <Card rows>
        <Row
          icon={Mail}
          title={t("email")}
          text={info.contactEmail}
          action={Copy}
          done={emailCopied ? t("email_copied") : null}
          onClick={() => void processor.copyEmail()}
        />
        <Row
          icon={Globe}
          title={t("site")}
          text={addressShown(info.siteUrl)}
          action={ExternalLink}
          onClick={() => void processor.openSite()}
        />
        <Row
          icon={Bug}
          title={t("report_issue")}
          text={t("report_issue_text")}
          action={ExternalLink}
          onClick={() => void processor.reportIssue()}
        />
      </Card>

      <Header>{t("open_source")}</Header>
      <Card rows>
        <Row
          icon={Code}
          title={t("source_code")}
          text={addressShown(info.repoUrl)}
          action={ExternalLink}
          onClick={() => void processor.openSourceCode()}
        />
        {/* A file is downloaded, not a page opened */}
        <Row
          icon={Scale}
          title={t("licenses")}
          action={Download}
          onClick={() => void processor.openLicenses()}
        />
      </Card>
    </div>
  );
}

/** The app: its icon, its name and version; what it is - under them. */
function AppCard({ info }: { info: AppInfo }) {
  const { t } = useTranslation(["about", "common"]);
  return (
    <Card className="gap-4 p-4">
      <div className="flex items-center gap-4">
        <img src={appIcon} alt="" className="size-16 shrink-0 rounded-xl" />
        <div className="grid gap-0.5">
          <p className="text-lg font-medium">{t("common:app_name")}</p>
          <p className="text-sm text-muted-foreground">
            {t("version", { version: versionShown(info) })}
          </p>
        </div>
      </div>
      <p className="text-sm">{t("description")}</p>
    </Card>
  );
}

/** Free, under GPL-3.0, as is; the support of the project - in the brand's orange. */
function SupportCard({ onSupport }: { onSupport: () => void }) {
  const { t } = useTranslation("about");
  return (
    <Card className="items-center gap-3 border-primary/40 bg-accent p-4 text-center">
      <div className="flex size-12 items-center justify-center rounded-full bg-primary text-primary-foreground">
        <Coffee className="size-6" />
      </div>
      <p className="font-medium">{t("free_title")}</p>
      <p className="text-sm">{t("license")}</p>
      <p className="text-sm font-medium">{t("support_text")}</p>
      <Button onClick={onSupport}>
        <Coffee />
        {t("support")}
      </Button>
    </Card>
  );
}

/** A section of the page; `rows` - a list of lines parted by a border. */
function Card({
  rows = false,
  className,
  children,
}: {
  rows?: boolean;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div
      className={cn(
        "flex flex-col overflow-hidden rounded-(--radius-section) border border-border",
        rows && "divide-y divide-border",
        className,
      )}
    >
      {children}
    </div>
  );
}

function Header({ children }: { children: ReactNode }) {
  return <h3 className="px-1 pt-2 text-sm font-medium text-muted-foreground">{children}</h3>;
}

/** One line of a card: what it is and what it does - opens a page, downloads a file, copies. */
function Row({
  icon: Icon,
  title,
  text,
  action: Action,
  done = null,
  onClick,
}: {
  icon: LucideIcon;
  title: string;
  text?: string;
  action: LucideIcon;
  /** What has just been done, in the place of the action's icon. */
  done?: string | null;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex w-full items-center gap-4 px-4 py-3 text-left outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:ring-inset"
    >
      <Icon className="size-5 shrink-0 text-link" />
      <span className="grid min-w-0 flex-1 gap-0.5">
        <span className="text-sm">{title}</span>
        {text !== undefined && (
          <span className="truncate text-sm text-muted-foreground">{text}</span>
        )}
      </span>
      {done !== null ? (
        <span className="shrink-0 text-sm text-muted-foreground" role="status">
          {done}
        </span>
      ) : (
        <Action className="size-4 shrink-0 text-muted-foreground" />
      )}
    </button>
  );
}
