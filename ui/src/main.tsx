import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./app.css";
import { App } from "./App";
import { burnImages } from "./burn";

async function start() {
  // The scripted evening is for developing the page in a browser; the real build has no demo.
  if (__DEMO__ && (!window.ipc || import.meta.env.MODE === "demo")) await import("./demo");
  const b = burnImages();
  document.documentElement.style.setProperty("--burn-mask", b.mask);
  document.documentElement.style.setProperty("--burn-edge", b.edge);
  createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
}
void start();
