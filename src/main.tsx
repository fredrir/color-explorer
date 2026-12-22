import "../mobx.config";
import { initEngine } from "@api/engine";
import "./index.css";

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new Error("missing #root element");
}

// stores call the engine while their modules load
await initEngine();
const [{ App }, { startSession }] = await Promise.all([
  import("./app"),
  import("@lib/session"),
]);
await startSession();

createRoot(rootElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
