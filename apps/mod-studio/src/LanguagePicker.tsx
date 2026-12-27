import React from "react";
import { Languages } from "lucide-react";
import { language, setLanguage } from "./i18n";

export function LanguagePicker() {
  const next = language() === "en" ? "zh-CN" : "en";
  return (
    <button
      type="button"
      className="languagePicker"
      lang={next}
      title={next === "en" ? "Switch to English" : "切换到简体中文"}
      onClick={() => setLanguage(next)}
    >
      <Languages size={16} aria-hidden="true" />
      {next === "en" ? "English" : "简体中文"}
    </button>
  );
}
