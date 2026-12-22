import { pickScreenColor, samplerSupported } from "@api/native";
import { action, observable } from "mobx";

import { colorStore } from "./color-store";

class PickerStore {
  @observable accessor supported = false;

  async detect() {
    this.setSupported(await samplerSupported().catch(() => false));
  }

  async pick() {
    const color = await pickScreenColor().catch(console.error);
    if (color) colorStore.activate(color);
  }

  @action
  private setSupported(supported: boolean) {
    this.supported = supported;
  }
}

export const pickerStore = new PickerStore();
