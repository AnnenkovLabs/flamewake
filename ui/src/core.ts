// The page's side of docs/ROOM.md: typed messages, send(), and one store with one reducer from `tell` to state.
import { useSyncExternalStore } from "react";

/** The language of speech. The page can speak more of them, see `localeOf`. */
export type Lang = "ru" | "uk" | "en";
export type Locale = "en" | "ru" | "uk" | "es" | "pt-BR" | "ja" | "zh-Hans";
export type System = "linux" | "macos" | "windows";
export type Need = "key" | "ears" | "plugin" | "accessibility" | "screen" | "microphone";
export type FireState = "off" | "listening" | "thinking" | "working" | "waiting" | "needs";
export type ActState = "now" | "done" | "failed" | "cancelled";

export interface Settings {
  key: boolean;
  lang: Lang;
  usd_per_hour: number;
  private: string[];
  terms: string[];
  talk_key: string;
  mic: string | null;
  calm: boolean;
  autostart: boolean;
  met: boolean;
}

export type Tell =
  | { type: "hello"; system: System; version: string; settings: Settings; mics: string[]; needs: Need[] }
  | { type: "state"; state: FireState; text?: string }
  | { type: "level"; value: number }
  | { type: "heard"; firm: string; loose: string; done: boolean }
  | { type: "said"; id: number; text: string; kind: "task" | "dictation" | "typed"; at: number }
  | { type: "act"; said: number; id: string; text: string; state: ActState; why: string }
  | { type: "answer"; said: number; text: string }
  | { type: "fuse"; text: string; left: number; total: number }
  | { type: "notes"; items: string[] }
  | { type: "spent"; hour: number; limit: number }
  | { type: "study"; text: string }
  | { type: "check"; what: string; ok: boolean; text: string; progress: number }
  | { type: "behind" };

export type Ask =
  | { type: "ready" }
  | { type: "say"; text: string }
  | { type: "talk"; on: boolean }
  | { type: "stop" }
  | { type: "clear" }
  | { type: "note"; old: string; new: string }
  | { type: "set"; name: keyof Settings; value: unknown }
  | { type: "check"; what: string }
  | { type: "study" }
  | { type: "fix"; what: string }
  | { type: "cancel_download" }
  | { type: "open"; what: "key_page" | "data" }
  | { type: "quit" }
  | { type: "window"; do: "drag" | "hide" | "minimize" };

declare global {
  interface Window {
    ipc?: { postMessage(message: string): void };
    flamewake?: (tell: Tell) => void;
  }
  const __DEMO__: boolean;
}

export interface Said { id: number; text: string; kind: string; at: number; fresh: boolean }
export interface Act { key: string; said: number; text: string; state: ActState; why: string; t0: number; t1: number }
export interface Answer { key: number; said: number; text: string; fresh: boolean }
export interface Check { ok: boolean; text: string; progress: number }
export interface Study { phase: "idle" | "working" | "done" | "failed"; lines: string[]; before: number }
export interface Fuse { text: string; left: number; total: number }
export type View = "talk" | "memory" | "settings" | "e1" | "e2" | "e3" | "e4" | "e5";
export const views: View[] = ["talk", "memory", "settings"];

export interface State {
  ready: boolean;
  /** The core did not answer. */
  offline: boolean;
  system: System;
  version: string;
  settings: Settings;
  mics: string[];
  perms: Need[];
  fire: FireState;
  needs: string;
  heard: { firm: string; loose: string; done: boolean };
  /** Recognition could not keep up and the microphone was closed; said for a moment. */
  behind: boolean;
  said: Said[];
  acts: Act[];
  answers: Answer[];
  fuse: Fuse | null;
  notes: string[];
  spent: { hour: number; limit: number };
  checks: Record<string, Check>;
  flash: Record<string, number>;
  view: View;
  wave: { x: number; y: number; w: number; h: number } | null;
  draft: string;
  everHeard: boolean;
  awayFromBottom: boolean;
  lit: boolean;
  study: Study;
}

const locales: Locale[] = ["ru", "uk", "es", "pt-BR", "ja", "zh-Hans"];
/** The language of the system, as far as the page speaks it. */
const system: Locale = locales.find((l) => l.slice(0, 2) === navigator.language.slice(0, 2)) ?? "en";
const speech: Lang = system === "ru" || system === "uk" ? system : "en";

/** The page speaks the chosen language of speech. Someone who is heard in English reads it in the language of their system, if that one is not heard. */
export const localeOf = (lang: Lang): Locale => (lang === "en" && speech === "en" ? system : lang);

const settings0: Settings = {
  key: false, lang: speech, usd_per_hour: 3, private: [], terms: [], talk_key: "ControlRight", mic: null, calm: false, autostart: false, met: true,
};

let helloAt = 0;
let answerKey = 0;

export let state: State = {
  ready: false, offline: false, system: "linux", version: "", settings: settings0, mics: [], perms: [], fire: "off", needs: "",
  heard: { firm: "", loose: "", done: false }, behind: false, said: [], acts: [], answers: [], fuse: null, notes: [], spent: { hour: 0, limit: 3 },
  checks: {}, flash: {}, view: "talk", wave: null, draft: "", everHeard: false, awayFromBottom: false, lit: false,
  study: { phase: "idle", lines: [], before: 0 },
};

/** Values that change 30 times a second go around the store: the fire reads them every frame. */
export const live = { level: 0, pressX: 0.5, pressAt: 0 };
const levelSubs = new Set<(v: number) => void>();
export const onLevel = (f: (v: number) => void) => (levelSubs.add(f), () => void levelSubs.delete(f));

const subs = new Set<() => void>();
const subscribe = (f: () => void) => (subs.add(f), () => void subs.delete(f));
export function patch(p: Partial<State>) {
  state = { ...state, ...p };
  subs.forEach((f) => f());
}
export function useStore<T>(select: (s: State) => T): T {
  return useSyncExternalStore(subscribe, () => select(state));
}
export const subscribeStore = subscribe;

let transport = (ask: Ask) => window.ipc?.postMessage(JSON.stringify(ask));
/** Only the scripted stand-in replaces the way out; the real window never does. */
export const setTransport = (t: (ask: Ask) => void) => { transport = t; };

export function send(ask: Ask) {
  transport(ask);
}

const isFresh = () => state.ready && Date.now() - helloAt > 1500;

function upsert<T extends { key: string }>(list: T[], item: T): T[] {
  const i = list.findIndex((x) => x.key === item.key);
  return i < 0 ? [...list, item] : list.map((x, j) => (j === i ? item : x));
}

function reduce(s: State, tell: Tell): State {
  switch (tell.type) {
    case "hello": {
      const first = !s.ready;
      if (first) helloAt = Date.now();
      let view = s.view;
      // After "Разжечь" the first room is chosen by the wave from the coal, not here.
      if (!(view === "e1" && s.lit)) {
        if (first && !tell.settings.met && view === "talk") view = "e1";
        if (view.startsWith("e") && tell.settings.met) view = "talk";
      }
      return { ...s, ready: true, offline: false, system: tell.system, version: tell.version, settings: tell.settings, mics: tell.mics, perms: tell.needs, view };
    }
    case "state":
      return { ...s, fire: tell.state, needs: tell.state === "needs" ? tell.text ?? "" : "" };
    case "level":
      live.level = tell.value;
      levelSubs.forEach((f) => f(tell.value));
      return s;
    case "heard":
      return { ...s, heard: { firm: tell.firm, loose: tell.loose, done: tell.done }, everHeard: s.everHeard || (tell.done && tell.firm.length > 0) };
    case "behind":
      return { ...s, behind: true };
    case "said": {
      if (s.said.some((x) => x.id === tell.id)) return s;
      const said = [...s.said, { id: tell.id, text: tell.text, kind: tell.kind, at: tell.at, fresh: isFresh() }].sort((a, b) => a.at - b.at);
      return { ...s, said, heard: { firm: "", loose: "", done: false } };
    }
    case "act": {
      const key = `${tell.said}:${tell.id}`;
      const old = s.acts.find((a) => a.key === key);
      const now = Date.now();
      const ended = tell.state !== "now";
      const act: Act = { key, said: tell.said, text: tell.text, state: tell.state, why: tell.why, t0: old?.t0 ?? now, t1: ended ? old?.t1 && old.state !== "now" ? old.t1 : now : 0 };
      return { ...s, acts: upsert(s.acts, act) };
    }
    case "answer":
      return { ...s, answers: [...s.answers, { key: ++answerKey, said: tell.said, text: tell.text, fresh: isFresh() }] };
    case "fuse":
      return { ...s, fuse: tell.left <= 0 ? null : { text: tell.text, left: tell.left, total: tell.total } };
    case "notes":
      return { ...s, notes: tell.items };
    case "spent":
      return { ...s, spent: { hour: tell.hour, limit: tell.limit } };
    case "study": {
      if (s.study.phase !== "working" || s.study.lines.at(-1) === tell.text) return s;
      return { ...s, study: { ...s.study, lines: [...s.study.lines, tell.text] } };
    }
    case "check": {
      const study = tell.what === "study" && s.study.phase === "working" ? { ...s.study, phase: tell.ok ? "done" as const : "failed" as const } : s.study;
      const checks = { ...s.checks, [tell.what]: { ok: tell.ok, text: tell.text || (tell.ok ? "" : s.checks[tell.what]?.text ?? ""), progress: tell.progress } };
      return { ...s, checks, study };
    }
    default:
      return s;
  }
}

let behindTimer = 0;

export function dispatch(tell: Tell) {
  if (tell.type === "behind") {
    window.clearTimeout(behindTimer);
    behindTimer = window.setTimeout(() => patch({ behind: false }), 10_000);
  }
  const next = reduce(state, tell);
  if (next !== state) {
    state = next;
    subs.forEach((f) => f());
  }
}

/** The core calls this. It is defined before `ready` is sent. */
export function connect() {
  window.flamewake = dispatch;
  retry();
}

/** Asks the core to say hello again. If it stays silent for 4 s the page shows that it is alone. */
export function retry() {
  patch({ offline: false });
  send({ type: "ready" });
  window.setTimeout(() => {
    if (!state.ready) patch({ offline: true });
  }, 4000);
}

/** Changes a setting at once on the page and asks the core; the core's next `hello` is the truth. */
export function setSetting<K extends keyof Settings>(name: K, value: Settings[K]) {
  patch({ settings: { ...state.settings, [name]: value }, flash: { ...state.flash, [name]: Date.now() } });
  send({ type: "set", name, value });
}

export function goto(view: View, from?: Element | null) {
  if (view === state.view) return;
  let wave = null;
  const stage = document.getElementById("stage");
  if (from && stage) {
    const a = from.getBoundingClientRect(), b = stage.getBoundingClientRect();
    wave = { x: a.left - b.left, y: a.top - b.top, w: a.width, h: a.height };
  }
  patch({ view, wave });
}

/** "Познакомиться": the agent looks around with read-only commands and writes notes; the page only watches. */
export function startStudy() {
  const { [ "study" ]: _gone, ...checks } = state.checks;
  patch({ checks, study: { phase: "working", lines: [], before: state.notes.length } });
  send({ type: "study" });
}

export function pressAt(x: number) {
  live.pressX = x;
  live.pressAt = performance.now();
}

/** The longest message the engine takes, see `Ask::valid` in src/room.rs. */
export const SAY_LIMIT = 8000;

export function say(text: string) {
  const t = text.trim();
  if (!t || t.length > SAY_LIMIT) return false;
  send({ type: "say", text: t });
  patch({ draft: "" });
  if (state.view !== "talk" && !state.view.startsWith("e")) goto("talk");
  return true;
}

export function windowDo(what: "drag" | "hide" | "minimize") {
  send({ type: "window", do: what });
}
