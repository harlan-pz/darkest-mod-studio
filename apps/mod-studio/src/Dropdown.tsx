import React, { useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown } from "lucide-react";

type Props = {
  label: string;
  value: string;
  options: { value: string; label: React.ReactNode }[];
  onChange: (value: string) => void;
  disabled?: boolean;
};

export function Dropdown({ label, value, options, onChange, disabled }: Props) {
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const [active, highlight] = useState<number | null>(null);
  const index = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );
  const open = active !== null && !disabled;
  const close = () => highlight(null);
  const choose = (i: number) => {
    close();
    if (options[i] && options[i].value !== value) onChange(options[i].value);
    trigger.current?.focus({ preventScroll: true });
  };
  useLayoutEffect(() => {
    if (!open) return;
    const anchor = trigger.current!,
      list = menu.current!;
    const rect = anchor.getBoundingClientRect();
    const below = innerHeight - rect.bottom - 12;
    const up =
      below < Math.min(320, options.length * 38 + 12) && rect.top > below;
    const width = Math.min(innerWidth - 24, Math.max(165, rect.width));
    Object.assign(list.style, {
      width: width + "px",
      left: Math.max(12, Math.min(rect.left, innerWidth - width - 12)) + "px",
      top: up ? "auto" : rect.bottom + 5 + "px",
      bottom: up ? innerHeight - rect.top + 5 + "px" : "auto",
      maxHeight: Math.min(320, up ? rect.top - 12 : below) + "px",
    });
    const outside = (e: Event) => {
      // A scroll queued while bringing the trigger into view can fire after opening.
      if (
        e.type === "scroll" &&
        anchor.getBoundingClientRect().top === rect.top
      )
        return;
      if (
        !list.contains(e.target as Node) &&
        !anchor.contains(e.target as Node)
      )
        close();
    };
    document.addEventListener("pointerdown", outside, true);
    document.addEventListener("scroll", outside, true);
    window.addEventListener("resize", close);
    window.addEventListener("blur", close);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("scroll", outside, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("blur", close);
    };
  }, [open, options.length]);
  useLayoutEffect(() => {
    if (active !== null)
      menu.current?.children[active]?.scrollIntoView({ block: "nearest" });
  }, [active]);
  const keyDown = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    const last = options.length - 1;
    switch (e.key) {
      case "ArrowDown":
        highlight(active === null ? index : Math.min(last, active + 1));
        break;
      case "ArrowUp":
        highlight(active === null ? index : Math.max(0, active - 1));
        break;
      case "Home":
        highlight(0);
        break;
      case "End":
        highlight(last);
        break;
      case "Enter":
      case " ":
        if (active === null) highlight(index);
        else choose(active);
        break;
      case "Escape":
        if (!open) return;
        close();
        break;
      case "Tab":
        close();
        return;
      default:
        return;
    }
    e.preventDefault();
  };
  return (
    <>
      <button
        type="button"
        className="dropdown"
        role="combobox"
        aria-label={label}
        title={label}
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        aria-haspopup="listbox"
        aria-activedescendant={open ? id + "-" + active : undefined}
        disabled={disabled || !options.length}
        ref={trigger}
        onClick={() => highlight(open ? null : index)}
        onKeyDown={keyDown}
        onBlur={close}
      >
        <span>{options[index]?.label}</span>
        <ChevronDown />
      </button>
      {open &&
        createPortal(
          <div
            ref={menu}
            id={id}
            role="listbox"
            aria-label={label}
            className="dropdownList"
            onMouseDown={(e) => e.preventDefault()}
            onClick={(e) => e.stopPropagation()}
          >
            {options.map((o, i) => (
              <div
                id={id + "-" + i}
                role="option"
                key={o.value}
                aria-selected={o.value === value}
                data-active={active === i}
                onClick={() => choose(i)}
              >
                <span>{o.label}</span>
                {value === o.value && <Check />}
              </div>
            ))}
          </div>,
          trigger.current!.closest("dialog,.app") || document.body,
        )}
    </>
  );
}
