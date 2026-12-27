import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { language, setLanguage } from "./i18n";
import { LanguagePicker } from "./LanguagePicker";

it("语言按钮直接显示目标语言，不再展开下拉框", () => {
  const initial = language();
  try {
    for (const [current, target, label] of [
      ["zh-CN", "en", "English"],
      ["en", "zh-CN", "简体中文"],
    ]) {
      setLanguage(current);
      const html = renderToStaticMarkup(<LanguagePicker />);
      expect(html).toMatch(/^<button /);
      expect(html).toContain(`lang="${target}"`);
      expect(html).toContain(`${label}</button>`);
      expect(html).not.toContain("aria-haspopup");
    }
  } finally {
    setLanguage(initial);
  }
});
