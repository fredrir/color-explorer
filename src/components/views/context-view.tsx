import { backdropStore } from "./context/backdrop-store";
import { Pane } from "./context/pane";

export function ContextView() {
  return (
    <div className="h-full overflow-y-auto">
      <div className="grid min-h-full grid-cols-2">
        <Pane label="Light backdrop" backdrop={backdropStore.light} />
        <Pane label="Dark backdrop" backdrop={backdropStore.dark} />
      </div>
    </div>
  );
}
