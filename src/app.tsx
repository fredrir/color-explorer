import "@lib/platform";

import { Inspector } from "@components/inspector/inspector";
import { AppLayout } from "@components/shell/app-layout";
import { ColorActions } from "@components/shell/color-actions";
import { Stage } from "@components/shell/stage";
import { ViewSwitcher } from "@components/shell/view-switcher";

export function App() {
  return (
    <AppLayout
      center={<ViewSwitcher />}
      trailing={<ColorActions />}
      stage={<Stage />}
      inspector={<Inspector />}
    />
  );
}
