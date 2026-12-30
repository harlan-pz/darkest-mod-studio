import { t } from "./impact";
import { Pin } from "lucide-react";
import { tr } from "./i18n";
import React, { useLayoutEffect, useRef, useState } from "react";
import {
  ToggleLeft,
  ToggleRight,
  FolderPlus,
  ChevronRight,
  Plus,
  ArrowUpToLine,
  ArrowDownToLine,
  ListOrdered,
  Star,
  StarOff,
  FolderOpen,
  ExternalLink,
} from "lucide-react";
import { Group, Mod, workshopTargets } from "./model";

export type MenuTarget = {
  x: number;
  y: number;
  mods: Mod[];
  trigger: HTMLElement;
};

type Props = {
  target: MenuTarget;
  locked: string[];
  lock: (id: string) => void;
  sort: (id: string) => void;
  favorites: string[];
  active: ReadonlySet<string>;
  groups: Group[];
  enable: (ids: string[], yes: boolean) => void;
  addToGroup: (ids: string[], name?: string) => void;
  close: () => void;
  move: (ids: string[], position?: number) => void;
  favorite: (ids: string[], add: boolean) => void;
  reveal: (ids: string[], workshop: boolean) => void;
};

export function ModMenu({
  target,
  locked,
  lock,
  sort,
  favorites,
  active,
  groups,
  enable,
  addToGroup,
  close,
  move,
  favorite,
  reveal,
}: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const groupButton = useRef<HTMLButtonElement>(null);
  const submenu = useRef<HTMLDivElement>(null);
  const hideGroups = useRef(0);
  const [showGroups, setShowGroups] = useState(false);
  const ids = target.mods.map((m) => m.id);
  const selected = new Set(ids);
  const enabled = ids.filter((id) => active.has(id)).length;
  const pages = workshopTargets(target.mods);
  const starred = new Set(favorites);
  const added = ids.filter((id) => starred.has(id)).length;
  const many = ids.length > 1;
  const title = many
    ? tr("已选 ") + ids.length + tr(" 个模组")
    : target.mods[0].title;
  const count = (n: number) => many && <small>{n}</small>;
  useLayoutEffect(() => {
    const menu = ref.current!;
    menu.style.left =
      Math.max(8, Math.min(target.x, innerWidth - menu.offsetWidth - 8)) + "px";
    menu.style.top =
      Math.max(8, Math.min(target.y, innerHeight - menu.offsetHeight - 8)) +
      "px";
    menu.querySelector("button")?.focus({ preventScroll: true });
    const rowTop = target.trigger.getBoundingClientRect().top;
    const outside = (e: Event) => {
      // A scroll that brought the row into view may still be queued when the menu opens.
      if (
        e.type === "scroll" &&
        target.trigger.getBoundingClientRect().top === rowTop
      )
        return;
      if (!menu.contains(e.target as Node)) close();
    };
    document.addEventListener("pointerdown", outside, true);
    document.addEventListener("scroll", outside, true);
    window.addEventListener("resize", close);
    window.addEventListener("blur", close);
    return () => {
      clearTimeout(hideGroups.current);
      document.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("scroll", outside, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("blur", close);
    };
  }, [target, close]);

  useLayoutEffect(() => {
    const list = submenu.current;
    if (!list) return;
    const anchor = groupButton.current!.getBoundingClientRect();
    const parent = ref.current!.getBoundingClientRect();
    const left =
      parent.right + list.offsetWidth + 8 <= innerWidth
        ? parent.right - 2
        : parent.left - list.offsetWidth + 2;
    list.style.left = Math.max(8, left) + "px";
    list.style.top =
      Math.max(
        8,
        Math.min(anchor.top - 6, innerHeight - list.offsetHeight - 8),
      ) + "px";
  }, [showGroups]);

  const enterGroups = () => {
    clearTimeout(hideGroups.current);
    setShowGroups(true);
    requestAnimationFrame(() =>
      submenu.current?.querySelector("button")?.focus({ preventScroll: true }),
    );
  };
  const keyDown = (e: React.KeyboardEvent) => {
    clearTimeout(hideGroups.current);
    e.stopPropagation();
    const inGroups = submenu.current?.contains(e.target as Node);
    if (e.key === "ArrowRight" && e.target === groupButton.current) {
      e.preventDefault();
      enterGroups();
      return;
    }
    if (showGroups && (e.key === "ArrowLeft" || e.key === "Escape")) {
      e.preventDefault();
      setShowGroups(false);
      groupButton.current?.focus({ preventScroll: true });
      return;
    }
    if (e.key === "Escape" || e.key === "Tab") {
      close();
      target.trigger.focus({ preventScroll: true });
      return;
    }
    const buttons = [
      ...(inGroups
        ? submenu.current!
        : ref.current!
      ).querySelectorAll<HTMLButtonElement>(":scope > button:enabled"),
    ];
    const i = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const n = buttons.length;
    const index: Record<string, number> = {
      ArrowDown: (i + 1) % n,
      ArrowUp: (i + n - 1) % n,
      Home: 0,
      End: n - 1,
    };
    if (Object.hasOwn(index, e.key)) {
      e.preventDefault();
      if (!inGroups) setShowGroups(false);
      buttons[index[e.key]].focus();
    }
  };
  return (
    <div
      className="modMenu"
      role="menu"
      aria-label={title}
      ref={ref}
      onKeyDown={keyDown}
      onPointerOver={(e) => {
        const target = e.target as Element;
        const button = target.closest("button");
        if (
          submenu.current?.contains(target) ||
          button === groupButton.current
        ) {
          clearTimeout(hideGroups.current);
          setShowGroups(true);
        } else if (showGroups && button) {
          // Allow a diagonal path across adjacent items into the submenu.
          clearTimeout(hideGroups.current);
          hideGroups.current = window.setTimeout(() => {
            if (submenu.current?.contains(document.activeElement))
              groupButton.current?.focus({ preventScroll: true });
            setShowGroups(false);
          }, 350);
        }
      }}
      onClick={(e) => {
        const button = (e.target as Element).closest("button:enabled");
        if (button && button !== groupButton.current) close();
      }}
    >
      <div className="menuTitle" title={title}>
        {title}
      </div>
      {enabled < ids.length && (
        <button role="menuitem" onClick={() => enable(ids, true)}>
          <ToggleRight />
          {tr("启用")}
          {count(ids.length - enabled)}
        </button>
      )}
      {enabled > 0 && (
        <button role="menuitem" onClick={() => enable(ids, false)}>
          <ToggleLeft />
          {tr("禁用")}
          {count(enabled)}
        </button>
      )}
      <hr />
      <button role="menuitem" onClick={() => move(ids, 1)}>
        <ArrowUpToLine />
        {tr("置顶")}
      </button>
      <button role="menuitem" onClick={() => move(ids, Infinity)}>
        <ArrowDownToLine />
        {tr("置底")}
      </button>
      <button role="menuitem" onClick={() => move(ids)}>
        <ListOrdered />
        {tr("移动到指定位置")}
      </button>
      <hr />
      {!many && !!enabled && (
        <>
          <button role="menuitem" onClick={() => lock(ids[0])}>
            <Pin />
            {locked.includes(ids[0])
              ? t("解除排序锁定", "Unpin position")
              : t("智能排序时锁定", "Pin during smart sort")}
          </button>
          <button role="menuitem" onClick={() => sort(ids[0])}>
            <ListOrdered />
            {t("指定上下关系", "Priority rules")}
          </button>
          <hr />
        </>
      )}
      {added < ids.length && (
        <button role="menuitem" onClick={() => favorite(ids, true)}>
          <Star />
          {tr("收藏")}
          {count(ids.length - added)}
        </button>
      )}
      {added > 0 && (
        <button role="menuitem" onClick={() => favorite(ids, false)}>
          <StarOff />
          {tr("取消收藏")}
          {count(added)}
        </button>
      )}
      <button
        ref={groupButton}
        role="menuitem"
        aria-haspopup="menu"
        aria-expanded={showGroups}
        onClick={enterGroups}
      >
        <FolderPlus />
        {tr("添加到分组")}
        <ChevronRight className="push" />
      </button>
      {showGroups && (
        <div
          className="modMenu modGroups"
          role="menu"
          aria-label={tr("选择分组")}
          ref={submenu}
        >
          <button role="menuitem" onClick={() => addToGroup(ids)}>
            <Plus />
            {tr("新建分组")}
          </button>
          {groups.length > 0 && <hr />}
          {groups.map((g) => {
            const remaining =
              ids.length - g.ids.filter((id) => selected.has(id)).length;
            return (
              <button
                key={g.name}
                role="menuitem"
                disabled={!remaining}
                title={g.name}
                onClick={() => addToGroup(ids, g.name)}
              >
                <FolderOpen />
                <span>{g.name}</span>
                {!remaining ? (
                  <small>{tr("已加入")}</small>
                ) : (
                  many && <small>+{remaining}</small>
                )}
              </button>
            );
          })}
        </div>
      )}
      <hr />
      <button role="menuitem" onClick={() => reveal(ids, false)}>
        <FolderOpen />
        {tr("打开模组目录")}
        {count(ids.length)}
      </button>
      <button
        role="menuitem"
        disabled={!pages.length}
        title={
          pages.length ? tr("每个工坊页面只打开一次") : tr("没有可用的工坊 ID")
        }
        onClick={() => reveal(pages, true)}
      >
        <ExternalLink />
        {tr("打开创意工坊页面")}
        {count(pages.length)}
      </button>
    </div>
  );
}
