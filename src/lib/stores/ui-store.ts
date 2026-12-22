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

  @action
  setView(id: ViewId) {
    this.view = id;
  }
}

export const uiStore = new UiStore();
