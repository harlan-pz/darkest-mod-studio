import React, { useLayoutEffect, useRef, useState } from "react";
import { Dialog } from "./ui";
import { tr } from "./i18n";

type Changes = {
  review: (done: () => void) => void;
  invalid?: boolean;
  discard: () => void;
  description: string;
};
export type Guard = {
  changed: React.MutableRefObject<Changes | null>;
  go: (next: () => void) => void;
};
export function RegisterChanges({
  guard,
  changes,
}: {
  guard: Guard;
  changes: Changes | null;
}) {
  useLayoutEffect(() => {
    if (!changes) return;
    guard.changed.current = changes;
    return () => {
      if (guard.changed.current === changes) guard.changed.current = null;
    };
  }, [guard, changes]);
  return null;
}
export function useLeaveGuard() {
  const changed = useRef<Changes | null>(null);
  const [pending, request] = useState<{ next: () => void; changes: Changes }>();
  function go(next: () => void) {
    if (changed.current) request({ next, changes: changed.current });
    else next();
  }
  const cancel = () => request(undefined);
  const dialog = pending && (
    <Dialog title={tr("有尚未保存的修改")} close={cancel}>
      <p>{pending.changes.description}</p>
      {pending.changes.invalid && (
        <p className="warning">{tr("请先修正无效的数值。")}</p>
      )}
      <div className="dialogFoot flex wrap">
        <button onClick={cancel}>{tr("取消")}</button>
        <button
          className="discard"
          onClick={() => {
            cancel();
            pending.changes.discard();
            pending.next();
          }}
        >
          {tr("放弃修改")}
        </button>
        <button
          className="primary"
          disabled={pending.changes.invalid}
          onClick={() => {
            cancel();
            pending.changes.review(pending.next);
          }}
        >
          {tr("保存并继续")}
        </button>
      </div>
    </Dialog>
  );
  return { guard: { changed, go }, dialog };
}
