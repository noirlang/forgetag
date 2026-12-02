import React from "react";
import { Download, ExternalLink, Github, RefreshCw, Upload } from "lucide-react";
import {
  Button,
  Checkbox,
  Dialog,
  Empty,
  List,
  Row,
  Segmented,
  Switch,
  Tabs,
  toast,
  useTheme,
} from "@noirlang/components";
import logoUrl from "../assets/logo.png";
import { api, isTauri } from "../api";
import { useI18n, type LocalePreference } from "../i18n";
import type { OcrSettings, UpdateState } from "../types";
import { checkForUpdate, UPDATE_REPO_URL } from "../update";

const CREATOR_URL = "https://github.com/noirlang";

function GeneralTab() {
  const { t, preference, setPreference } = useI18n();
  const { theme, setTheme } = useTheme();

  return (
    <List>
      <Row
        title={t("settings.theme")}
        chevron={false}
        trailing={
          <Segmented
            label={t("settings.theme")}
            size="sm"
            value={theme}
            onChange={setTheme}
            options={[
              { value: "system", label: t("common.system") },
              { value: "dark", label: t("settings.dark") },
              { value: "light", label: t("settings.light") },
            ]}
          />
        }
      />
      <Row
        title={t("settings.language")}
        chevron={false}
        trailing={
          <Segmented<LocalePreference>
            label={t("settings.language")}
            size="sm"
            value={preference}
            onChange={setPreference}
            options={[
              { value: "system", label: t("common.system") },
              { value: "tr", label: "Türkçe" },
              { value: "en", label: "English" },
            ]}
          />
        }
      />
    </List>
  );
}

function OcrTab({ pending }: { pending: number }) {
  const { t, errorMessage, languageName } = useI18n();
  const [settings, setSettings] = React.useState<OcrSettings | null>(null);
  const messageRef = React.useRef(errorMessage);
  messageRef.current = errorMessage;

  const load = React.useCallback(async () => {
    if (!isTauri()) return;
    try {
      setSettings(await api.ocrSettings());
    } catch (error) {
      toast.error(messageRef.current(error));
    }
  }, []);

  React.useEffect(() => {
    void load();
  }, [load]);

  async function apply(enabled: boolean, selected: string[]) {
    if (!settings) return;
    setSettings({ ...settings, enabled, selected });
    try {
      await api.setOcrSettings(enabled, selected);
    } catch (error) {
      toast.error(errorMessage(error));
      await load();
    }
  }

  async function reindex() {
    try {
      await api.reindexLibrary();
      toast({ title: t("toast.reindex"), tone: "info" });
      await load();
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }

  if (!settings) return <p className="settings-note">{t("ocr.checking")}</p>;

  return (
    <div className="settings-stack">
      {settings.available ? (
        <List footer={[t("ocr.description"), settings.version].filter(Boolean).join(" ")}>
          <Row
            title={t("ocr.auto")}
            chevron={false}
            trailing={
              <Switch
                label={t("ocr.auto")}
                checked={settings.enabled}
                onChange={(enabled) => void apply(enabled, settings.selected)}
              />
            }
          />
        </List>
      ) : (
        <Empty title={t("ocr.missing.title")}>{t("ocr.missing.body")}</Empty>
      )}

      {settings.available && settings.languages.length > 0 ? (
        <fieldset className="language-set" disabled={!settings.enabled}>
          <legend>{t("ocr.languages")}</legend>
          <div>
            {settings.languages.map((language) => {
              const checked = settings.selected.includes(language);
              return (
                <Checkbox
                  key={language}
                  checked={checked}
                  disabled={!settings.enabled || (checked && settings.selected.length === 1)}
                  onChange={(next) =>
                    void apply(
                      settings.enabled,
                      next
                        ? [...settings.selected, language]
                        : settings.selected.filter((item) => item !== language),
                    )
                  }
                >
                  {languageName(language)}
                </Checkbox>
              );
            })}
          </div>
        </fieldset>
      ) : null}

      {!settings.pdfTools ? <p className="settings-note">{t("ocr.pdfMissing")}</p> : null}

      <div className="settings-action">
        <span>
          <strong>{t("ocr.reindex")}</strong>
          <small>
            {pending > 0 ? t("ocr.pending", { count: pending }) : t("ocr.reindexHint")}
          </small>
        </span>
        <Button onClick={reindex}>
          <RefreshCw size={15} aria-hidden="true" />
          {t("ocr.reindex")}
        </Button>
      </div>
    </div>
  );
}

function BackupTab({
  busy,
  onExport,
  onImport,
}: {
  busy: boolean;
  onExport: () => void;
  onImport: () => void;
}) {
  const { t } = useI18n();

  return (
    <div className="settings-stack">
      <p className="settings-note">{t("backup.description")}</p>
      <div className="settings-action">
        <span>
          <strong>{t("backup.export")}</strong>
          <small>{t("backup.exportHint")}</small>
        </span>
        <Button tone="primary" disabled={busy} onClick={onExport}>
          <Download size={15} aria-hidden="true" />
          {t("backup.export")}
        </Button>
      </div>
      <div className="settings-action">
        <span>
          <strong>{t("backup.import")}</strong>
          <small>{t("backup.importHint")}</small>
        </span>
        <Button disabled={busy} onClick={onImport}>
          <Upload size={15} aria-hidden="true" />
          {t("backup.import")}
        </Button>
      </div>
    </div>
  );
}

function AboutTab({ version }: { version: string }) {
  const { t, errorMessage } = useI18n();
  const [update, setUpdate] = React.useState<UpdateState>({ status: "idle" });

  async function openUrl(url: string) {
    try {
      await api.openExternalUrl(url);
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }

  async function check() {
    setUpdate({ status: "checking" });
    try {
      setUpdate(await checkForUpdate(version));
    } catch {
      setUpdate({ status: "error", error: t("error.update") });
    }
  }

  return (
    <div className="settings-stack">
      <div className="about">
        <img src={logoUrl} alt="" />
        <div>
          <h3>forgetag</h3>
          <small>
            {t("about.version")} {version}
          </small>
          <p>{t("about.description")}</p>
        </div>
      </div>

      <div className="about-actions">
        <Button busy={update.status === "checking"} onClick={check}>
          <RefreshCw size={15} aria-hidden="true" />
          {update.status === "checking" ? t("about.checking") : t("about.check")}
        </Button>
        {update.status === "available" && update.url ? (
          <Button tone="primary" onClick={() => openUrl(update.url!)}>
            {t("about.download", { version: update.version ?? "" })}
            <ExternalLink size={14} aria-hidden="true" />
          </Button>
        ) : null}
        <Button tone="quiet" onClick={() => openUrl(UPDATE_REPO_URL)}>
          <Github size={15} aria-hidden="true" />
          {t("about.repository")}
        </Button>
        <Button tone="quiet" onClick={() => openUrl(CREATOR_URL)}>
          {t("about.creator")}
          <ExternalLink size={14} aria-hidden="true" />
        </Button>
      </div>

      <p className="settings-note" role="status" data-tone={update.status}>
        {update.status === "latest" ? t("about.latest") : null}
        {update.status === "available" ? t("about.available", { version: update.version ?? "" }) : null}
        {update.status === "error" ? update.error : null}
      </p>
    </div>
  );
}

export function SettingsDialog({
  open,
  version,
  pending,
  transferring,
  onClose,
  onExport,
  onImport,
}: {
  open: boolean;
  version: string;
  pending: number;
  transferring: boolean;
  onClose: () => void;
  onExport: () => void;
  onImport: () => void;
}) {
  const { t } = useI18n();

  return (
    <Dialog open={open} onClose={onClose} size="lg" title={t("settings.title")} closeLabel={t("common.close")}>
      <Tabs
        className="settings-tabs"
        label={t("settings.title")}
        defaultValue="general"
        items={[
          { value: "general", label: t("settings.general"), content: <GeneralTab /> },
          { value: "ocr", label: t("settings.ocr"), content: <OcrTab pending={pending} /> },
          {
            value: "backup",
            label: t("settings.backup"),
            content: <BackupTab busy={transferring} onExport={onExport} onImport={onImport} />,
          },
          { value: "about", label: t("settings.about"), content: <AboutTab version={version} /> },
        ]}
      />
    </Dialog>
  );
}
