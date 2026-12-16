// In the desktop app: starting at login, in the menu bar or tray only, what a click on its icon opens, and
// the panel's shortcut.

import { X } from "lucide-react";
import { type KeyboardEvent, useCallback, useEffect, useRef, useState } from "react";
import { desktopOs } from "../api/http";
import { type Shortcut, shortcut, startup, trayClick } from "../desktop";
import { Select, Switch } from "../ui/controls";
import { Tip, forUser, useFeedback } from "../ui/feedback";
import { Icon } from "../ui/icons";
import { tr } from "../i18n";

const windows = desktopOs === "Windows";

/** Linux tells the app of no click on its tray icon, nor lets it take a key everywhere under Wayland
 * (docs/desktop.md#linux). */
export function DesktopSystem() {
  const linux = desktopOs === "Linux";
  return (
    <div className="group settings">
      <StartAtLogin />
      {!linux && <TrayClick />}
      {!linux && <PanelShortcut />}
    </div>
  );
}

function StartAtLogin() {
  const { snack } = useFeedback();
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    startup.get().then(setOn, (e) => snack(forUser(tr("读取开机自启设置"), e)));
  }, [snack]);
  if (on === null) return null;
  const toggle = async (to: boolean) => {
    try {
      await startup.set(to);
      setOn(await startup.get());
    } catch (e) {
      snack(forUser(to ? tr("开启开机自启") : tr("关闭开机自启"), e));
    }
  };
  return <Switch label={tr("登录时启动")} sub={desktopOs === "macOS" ? tr("登录电脑后自动启动，仅显示在菜单栏") : tr("登录电脑后自动启动，仅显示在系统托盘")} on={on} onChange={toggle} />;
}

/** What a click on the menu bar or tray icon opens (docs/desktop.md#点击图标). */
function TrayClick() {
  const { snack } = useFeedback();
  const [main, setMain] = useState<boolean | null>(null);
  useEffect(() => {
    trayClick.get().then(setMain, (e) => (setMain(false), snack(forUser(tr("读取点击图标的设置"), e))));
  }, [snack]);
  if (main === null) return null;
  const pick = (to: "panel" | "main") =>
    trayClick.set(to === "main").then(
      () => setMain(to === "main"),
      (e) => snack(forUser(tr("保存点击图标的设置"), e)),
    );
  return (
    <Select
      look="row"
      label={windows ? tr("点击托盘图标") : tr("点击菜单栏图标")}
      items={[
        ["panel", tr("弹出小窗")],
        ["main", tr("打开主窗口")],
      ]}
      value={main ? "main" : "panel"}
      onChange={pick}
    />
  );
}

/** The modifier keys, as the app's shortcuts name them, in the order the system writes them. */
const MODIFIERS = ["control", "alt", "shift", "super"] as const;
type Modifier = (typeof MODIFIERS)[number];
const SIGNS: Record<Modifier, string> = windows
  ? { control: "Ctrl", alt: "Alt", shift: "Shift", super: "Win" }
  : { control: "⌃", alt: "⌥", shift: "⇧", super: "⌘" };

/** Keys whose `KeyboardEvent.code` is not what is written on them. */
const KEYS: Record<string, string> = {
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Backquote: "`",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

/** Pressed on their own, they only show what is held. */
const HELD = ["Control", "Alt", "AltGraph", "Shift", "Meta", "CapsLock", "Fn"];

/** As the system writes a shortcut, ⌃⌥K on macOS and Ctrl+Alt+K on Windows: of `keys`, the modifiers
 * among them and `key`, by its `KeyboardEvent.code`; without one yet, what is held so far. */
function written(keys: readonly string[], key?: string) {
  const last = key === undefined ? "…" : (KEYS[key] ?? key.replace(/^(Key|Digit)/, ""));
  return [...MODIFIERS.filter((m) => keys.includes(m)).map((m) => SIGNS[m]), last].join(windows ? "+" : "");
}

const held = (e: KeyboardEvent) => MODIFIERS.filter((m) => ({ control: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, super: e.metaKey })[m]);

/** The panel's global shortcut: none until picked here, by pressing it in the box. Esc, leaving the
 * box or the window, ends taking one (docs/desktop.md#小窗快捷键). */
function PanelShortcut() {
  const { snack } = useFeedback();
  const [saved, setSaved] = useState<Shortcut | null>();
  // While taking a new one: the modifiers held, and whether a key came without those that count.
  const [taking, setTaking] = useState<{ held: Modifier[]; bare: boolean } | null>(null);
  const box = useRef<HTMLButtonElement>(null);
  // One that can't be read shows as none, for a new one to take its place.
  const load = useCallback(() => shortcut.get().then(setSaved, (e) => (setSaved(null), snack(forUser(tr("读取小窗快捷键"), e)))), [snack]);
  useEffect(() => void load(), [load]);
  const on = taking !== null;
  // Stopped while taking one, so that pressing the same keys does not open the panel; started again
  // however that ends, the page going too.
  useEffect(() => {
    if (!on) return;
    shortcut.pause(true).catch((e) => snack(forUser(tr("停用小窗快捷键"), e)));
    const stop = () => setTaking(null);
    addEventListener("blur", stop);
    return () => {
      removeEventListener("blur", stop);
      shortcut.pause(false).then(load, (e) => snack(forUser(tr("恢复小窗快捷键"), e)));
    };
  }, [on, load, snack]);
  if (saved === undefined) return null;
  const start = () => {
    if (on) return;
    setTaking({ held: [], bare: false });
    // WebKit leaves a clicked button unfocused.
    box.current?.focus();
  };
  const press = (e: KeyboardEvent) => {
    if (!taking) return;
    e.preventDefault();
    const now = held(e);
    if (e.key === "Escape" && !now.length) setTaking(null);
    else if (HELD.includes(e.key)) setTaking({ held: now, bare: false });
    else if (!e.ctrlKey && !e.altKey && !e.metaKey) setTaking({ held: now, bare: true });
    else
      shortcut.set([...now, e.code].join("+")).then(
        // Out of the box: the Space of ⌃⌥Space, let go there, would click it and take one again.
        () => box.current?.blur(),
        (e) => snack(forUser(tr("设置小窗快捷键"), e)),
      );
  };
  const clear = () => shortcut.set(null).then(load, (e) => snack(forUser(tr("清除小窗快捷键"), e)));
  const keys = saved?.keys.split("+");
  const sub = taking
    ? taking.bare
      ? tr("须包含 {{v1}}", { v1: windows ? tr("Ctrl、Alt 或 Win") : tr("⌘、⌃ 或 ⌥") })
      : tr("按 Esc 取消")
    : saved?.taken
      ? tr("未生效，可能已被其他应用占用")
      : tr("在任何应用中按下，弹出或收起小窗");
  return (
    <div className="row">
      <div className="row-inner">
        <span className="folder-main">
          <span>{tr("小窗快捷键")}</span>
          <span className="folder-sub full">{sub}</span>
        </span>
        <button
          ref={box}
          className={taking ? "keys taking" : keys ? "keys" : "keys none"}
          onClick={start}
          onKeyDown={press}
          onKeyUp={(e) => taking && setTaking({ ...taking, held: held(e) })}
          onBlur={() => setTaking(null)}
        >
          {taking ? (taking.held.length ? written(taking.held) : tr("请按下快捷键")) : keys ? written(keys, keys.at(-1)) : tr("未设置")}
        </button>
        {keys && (
          // Hidden rather than gone while taking one, so that the box stays where it was clicked.
          <Tip label={tr("清除快捷键")}>
            <button className="icon-btn sm" onClick={clear} style={taking ? { visibility: "hidden" } : undefined}>
              <Icon of={X} size={16} />
            </button>
          </Tip>
        )}
      </div>
    </div>
  );
}
