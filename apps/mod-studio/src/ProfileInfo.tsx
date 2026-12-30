import React, { useState } from "react";
import { Pencil } from "lucide-react";
import {
  type Profile,
  type Mod,
  type Scan,
  type Settings,
  slotName,
  slotId,
} from "./model";
import { Picture, Dialog } from "./ui";
import { language, tr } from "./i18n";

export function linked(data: Scan, s: Settings, name: string) {
  return data.slots
    .filter(
      (slot) => !slot.empty && s.bindings[slotId(slot, data.account)] === name,
    )
    .map((slot) => slotName(slot, s, data.account));
}
export function ProfileInfo({
  profile: p,
  data,
  settings,
  items,
  save,
}: {
  profile: Profile;
  data: Scan;
  settings: Settings;
  items: Map<string, Mod>;
  save?: (changes: Partial<Profile>) => void;
}) {
  const [editing, open] = useState(false),
    [note, write] = useState(""),
    [cover, pick] = useState("");
  const image =
    items.get(p.cover ?? "") ??
    p.ids.map((id) => items.get(id)).find((item) => item?.imageCount);
  const targets = linked(data, settings, p.name);
  return (
    <div className="profileInfo">
      {image && (
        <div className="thumb profileCover">
          <Picture m={image} />
        </div>
      )}
      <div>
        <small>
          {tr("关联战役")} · {targets.join(" / ") || tr("未关联")}
        </small>
        {p.updated && (
          <small>
            {tr("更新于")} {new Date(p.updated).toLocaleString(language())}
          </small>
        )}
        {p.note && <p>{p.note}</p>}
      </div>
      {save && (
        <button
          className="flat push"
          onClick={() => {
            write(p.note || "");
            pick(p.cover || "");
            open(true);
          }}
        >
          <Pencil />
          {tr("备注与封面")}
        </button>
      )}
      {editing && save && (
        <Dialog title={tr("备注与封面")} close={() => open(false)}>
          <textarea
            placeholder={tr("方案备注")}
            value={note}
            maxLength={500}
            onChange={(e) => write(e.target.value)}
          />
          <h4>{tr("从方案模组选择封面")}</h4>
          <div className="coverList">
            <button aria-pressed={!cover} onClick={() => pick("")}>
              {tr("自动")}
            </button>
            {p.ids.map((id) => {
              const m = items.get(id);
              return m?.imageCount ? (
                <button
                  key={id}
                  className="thumb"
                  aria-pressed={id === cover}
                  title={m.title}
                  onClick={() => pick(id)}
                >
                  <Picture m={m} />
                </button>
              ) : null;
            })}
          </div>
          <div className="dialogFoot flex">
            <button onClick={() => open(false)}>{tr("取消")}</button>
            <button
              className="primary"
              onClick={() => {
                open(false);
                save({ note: note.trim(), cover });
              }}
            >
              {tr("保存")}
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
