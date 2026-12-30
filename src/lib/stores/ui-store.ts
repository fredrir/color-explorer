import { action, observable } from "mobx";

export const viewIds = [
  "solid",
  "context",
  "scale",
  "harmony",
  "samples",
] as const;

export type ViewId = (typeof viewIds)[number];

class UiStore {
  @observable accessor view: ViewId = "solid";
  @observable accessor inspectorOpen = false;

  @action
  setView(id: ViewId) {
    this.view = id;
  }

  @action
  toggleInspector() {
    this.inspectorOpen = !this.inspectorOpen;
  }
}

export const uiStore = new UiStore();
