// Paper and motion settings on <html>. Colours come from Mumcord's UI kit: Mumcord sets the
// --mumcord-* tokens and `data-mumcord-theme` on <html> and fires `mumcordthemechange` on a live theme
// change. The plugin may send `reducedMotion` in `init`; otherwise the media query decides.

const PAPERS = ["auto", "light", "dark", "dots", "grid", "plain"];

export function createTheme(onChange) {
  const root = document.documentElement;
  const motionQuery = matchMedia("(prefers-reduced-motion: reduce)");
  const state = { paper: "auto", reduced: null };

  // High contrast has a light and a dark variant; Mumcord names the base in its colour-scheme token.
  const isLight = () => {
    const mode = root.dataset.mumcordTheme;
    if (mode === "high-contrast") return getComputedStyle(root).getPropertyValue("--mumcord-color-scheme").trim().startsWith("light");
    return mode === "light";
  };

  const apply = () => {
    const theme = isLight() ? "light" : "dark";
    // light/dark force the paper colour; dots/grid/plain only change the pattern.
    root.dataset.paper = state.paper === "light" || state.paper === "dark" ? state.paper : theme;
    root.dataset.pattern = ["grid", "plain"].includes(state.paper) ? state.paper : "dots";
    root.dataset.motion = api.reducedMotion() ? "reduce" : "full";
    onChange();
  };

  const api = {
    set(msg) {
      if (typeof msg.reducedMotion === "boolean") state.reduced = msg.reducedMotion;
      if (PAPERS.includes(msg.paper)) state.paper = msg.paper;
      apply();
    },
    reducedMotion() {
      return state.reduced ?? motionQuery.matches;
    },
    pattern() {
      return root.dataset.pattern;
    },
  };
  motionQuery.addEventListener("change", apply);
  window.addEventListener("mumcordthemechange", apply);
  apply();
  return api;
}
