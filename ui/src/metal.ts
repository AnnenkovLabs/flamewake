// Molten copper and gold for metal-fx: the same liquid-metal shader, tinted with the flame instead of its preset.
// The component picks its look from PRESETS when it draws, so the gold preset is retuned here, before the first mount.
import { PRESETS, setSharedPreset } from "metal-fx";

export const molten = PRESETS.gold.modes.dark;
Object.assign(molten, { colorBack: "#ffc06a", colorTint: "#ffffffff", speed: 0.7, shiftRed: 0, shiftBlue: 0, softness: 0.4, repetition: 2, shaderOpacity: 1 });
if (__DEMO__) (window as unknown as Record<string, unknown>).__metal = { PRESETS, setSharedPreset, molten };

/** metal-fx throws where it gets no WebGL2, which would take the whole page down. It draws on an OffscreenCanvas where there is one. */
const probe = (typeof OffscreenCanvas === "undefined" ? document.createElement("canvas") : new OffscreenCanvas(1, 1)).getContext("webgl2") as WebGL2RenderingContext | null;
probe?.getExtension("WEBGL_lose_context")?.loseContext();
export const canMetal = !!probe;
