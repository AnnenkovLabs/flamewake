// The window: the fire at the bottom, the room above it, and the chrome that stays above the waves.
import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { DistortionWave, type DistortionWaveHandle } from "distortion-waves";
import { MetalText } from "metal-fx";
import { connect, goto, localeOf, retry, send, state, useStore, views, windowDo, type View } from "./core";
import { fireMayStart, openFireGate, startFire } from "./fire";
import { Cross, Minimize } from "./icons";
import { Evening, EveningBar, steps } from "./Evening";
import { Memory } from "./Memory";
import { Safe } from "./ui";
import { Settings } from "./Settings";
import { Talk } from "./Talk";
import { useWords } from "./words";

// Our colours, not a preset: flame, gold, white-hot, ember. Ahead of the front it is white-gold, behind it ember.
const palette = {
  colors: [[255, 122, 47], [255, 192, 106], [255, 244, 220], [217, 72, 15], [255, 122, 47], [255, 192, 106], [122, 27, 12]] as [number, number, number][],
  ahead: [255, 226, 170] as [number, number, number],
  behind: [217, 72, 15] as [number, number, number],
};

function Room({ view }: { view: View | null }) {
  if (!view) return null;
  if (view.startsWith("e")) return <Evening view={view} />;
  return view === "memory" ? <Memory /> : view === "settings" ? <Settings /> : <Talk />;
}

function Nav() {
  const w = useWords();
  const system = useStore((s) => s.system);
  const view = useStore((s) => s.view);
  const evening = view.startsWith("e");
  const drag = (e: React.PointerEvent) => {
    if (e.button === 0 && e.target === e.currentTarget) windowDo("drag");
  };
  return (
    <header className="chrome" onPointerDown={drag}>
      <div className="brand" data-hidden={view === "e1"}><Safe plain="Flamewake"><MetalText font="300 17px/1.2 Geologica, sans-serif" color="#ffc06a" strength={0.7} metalOpacity={0.55} innerShadow={null}>Flamewake</MetalText></Safe></div>
      {evening ? (
        <ol className="steps" aria-label={w.evening.stepsLabel}>
          {steps.map((s, i) => {
            const at = steps.indexOf(view);
            return (
              <li key={s} data-state={i < at ? "past" : i === at ? "now" : "next"}>
                <button type="button" disabled={i >= at} onClick={(e) => goto(s, e.currentTarget)} aria-current={i === at ? "step" : undefined}>{w.evening.steps[i]}</button>
              </li>
            );
          })}
        </ol>
      ) : (
        <nav className="rooms" aria-label={w.rooms}>
          {views.map((v) => (
            <button key={v} type="button" className="room-link" aria-current={v === view ? "page" : undefined} data-on={v === view} onClick={(e) => goto(v, e.currentTarget)}>{w.nav[v as "talk"]}</button>
          ))}
        </nav>
      )}
      <div className="win">
        {/* Hyprland has no minimized windows. */}
        {system !== "linux" && <button type="button" className="iconbtn" aria-label={w.minimize} title={w.minimize} onClick={() => windowDo("minimize")}><Minimize /></button>}
        <button type="button" className="iconbtn" aria-label={w.hide} title={w.hide} onClick={() => windowDo("hide")}><Cross /></button>
      </div>
    </header>
  );
}

function Offline() {
  const w = useWords();
  return (
    <main className="screen center">
      <div className="coal" aria-hidden="true" />
      <h1>{w.offlineTitle}</h1>
      <p className="lead">{w.offlineBody}</p>
      <button type="button" className="btn primary" onClick={retry}>{w.retry}</button>
    </main>
  );
}

/** The next room waits in the slot that is not showing; the wave carries the window over to it. */
function Rooms({ still }: { still: boolean }) {
  const view = useStore((s) => s.view);
  const wave = useStore((s) => s.wave);
  const evening = view.startsWith("e");
  const [slots, setSlots] = useState<[View | null, View | null]>([view, null]);
  const [revealed, setRevealed] = useState(false);
  const shown = useRef<View>(view);
  const handle = useRef<DistortionWaveHandle>(null);
  // The first picture for the lens is taken before the fire draws again (see holdFire).
  useLayoutEffect(() => {
    void Promise.race([handle.current?.prepare() ?? Promise.resolve(), new Promise((r) => window.setTimeout(r, 3500))]).then(() => window.setTimeout(openFireGate, 150));
  }, []);
  useEffect(() => {
    if (view === shown.current) return;
    shown.current = view;
    const target = revealed ? 0 : 1;
    setSlots((s) => (target === 0 ? [view, s[1]] : [s[0], view]));
    setRevealed(!revealed);
    // When the wave is over the old room goes, or it would keep working unseen.
    const t = window.setTimeout(() => setSlots(target === 0 ? [view, null] : [null, view]), 4000);
    return () => window.clearTimeout(t);
  }, [view]);
  const overlay = <div className="overlay">{evening && <EveningBar />}<Nav /></div>;
  return (
    <Safe plain={<div className="waves"><div className="view"><Room view={view} /></div>{overlay}</div>}>
      <DistortionWave
        ref={handle} prewarm={false} className="waves" revealed={revealed} revealedContent={<div className="view"><Room view={slots[1]} /></div>}
        palette={palette} type="vertical" source={wave ?? undefined} reducedMotion={still ? "always" : "never"}
        waveStyle={{ amplitude: 26, aberration: 0.5, particleCount: 40, rimStrength: 0.5 }}
        overlay={overlay}
      >
        <div className="view"><Room view={slots[0]} /></div>
      </DistortionWave>
    </Safe>
  );
}

export function App() {
  const ready = useStore((s) => s.ready);
  const offline = useStore((s) => s.offline);
  const view = useStore((s) => s.view);
  const calm = useStore((s) => s.settings.calm);
  const lang = useStore((s) => s.settings.lang);
  const canvas = useRef<HTMLCanvasElement>(null);
  const [reduced, setReduced] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
  const w = useWords();

  useEffect(() => { connect(); }, []);
  useEffect(() => { document.documentElement.lang = localeOf(lang); document.title = "Flamewake"; }, [lang]);
  useEffect(() => {
    const m = matchMedia("(prefers-reduced-motion: reduce)");
    const on = () => setReduced(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, []);
  const still = calm || reduced;
  const stillRef = useRef(still);
  stillRef.current = still;
  document.documentElement.dataset.calm = still ? "1" : "0";

  useEffect(() => {
    if (!canvas.current || !(ready || offline)) return;
    let stop = () => {};
    let gone = false;
    void (ready ? fireMayStart() : Promise.resolve()).then(() => {
      if (!gone && canvas.current) stop = startFire(canvas.current, () => (state.view === "e1" && !state.lit) || !state.ready, () => stillRef.current);
    });
    return () => { gone = true; stop(); };
  }, [ready, offline]);

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      // Typing anywhere in the conversation goes into the field.
      if (state.view === "talk" && e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey && !(e.target as Element).closest?.(e.key === " " ? "input, textarea, button" : "input, textarea")) document.querySelector<HTMLInputElement>(".field input")?.focus();
      if (e.key === "Escape" && !e.defaultPrevented && state.fire !== "off") send({ type: "stop" });
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);

  const style = { ["--room" as string]: view } as CSSProperties;
  const evening = view.startsWith("e");
  return (
    <div id="stage" className="stage" style={style} data-view={view} data-ready={ready} data-evening={evening}>
      <canvas className="fire" ref={canvas} aria-hidden="true" />
      {!ready ? (
        offline ? <Offline /> : <main className="screen center"><div className="coal breathing" aria-hidden="true" /><p className="lead" role="status">{w.loading}</p></main>
      ) : (
        <>
          <Rooms still={still} />
        </>
      )}
    </div>
  );
}
