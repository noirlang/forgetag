import "@fontsource-variable/bricolage-grotesque/standard.css";
import "@fontsource-variable/jetbrains-mono";
import "@noirlang/components/styles.css";
import "./styles.css";
import React from "react";
import ReactDOM from "react-dom/client";
import { NoirProvider, Toaster } from "@noirlang/components";
import { App } from "./app";
import { I18nProvider, useI18n } from "./i18n";

function LocalizedToaster() {
  const { t } = useI18n();
  return <Toaster position="bottom-right" closeLabel={t("common.close")} />;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <NoirProvider defaultTheme="system" storageKey="forgetag-theme">
      <I18nProvider>
        <App />
        <LocalizedToaster />
      </I18nProvider>
    </NoirProvider>
  </React.StrictMode>,
);
