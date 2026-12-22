import { samples, type Role, type Samples } from "@api/engine";
import { persist } from "@lib/persist";
import { colorStore } from "@lib/stores/color-store";
import { action, computed, observable } from "mobx";
import * as v from "valibot";

const categories = ["writing", "ui", "code"] as const;
const roleChoices = ["auto", "background", "text", "accent"] as const;

export type Category = (typeof categories)[number];
type RoleChoice = (typeof roleChoices)[number];

const preferences = v.object({
  category: v.picklist(categories),
  role: v.picklist(roleChoices),
});

class SamplesStore {
  @observable accessor category: Category = "writing";
  @observable accessor roleChoice: RoleChoice = "auto";

  constructor() {
    void persist(
      "samples",
      preferences,
      () => ({ category: this.category, role: this.roleChoice }),
      ({ category, role }) => {
        this.setCategory(category);
        this.setRole(role);
      },
    );
  }

  @computed
  get samples(): Samples {
    return samples(colorStore.intent, this.roleChoice);
  }

  get role(): Role {
    return this.samples.role;
  }

  get isRoleAutomatic(): boolean {
    return this.roleChoice === "auto";
  }

  @action
  setCategory(category: Category) {
    this.category = category;
  }

  @action
  setRole(role: RoleChoice) {
    this.roleChoice = role;
  }

  @action
  setRoleAutomatic(automatic: boolean) {
    this.roleChoice = automatic ? "auto" : this.role;
  }
}

export const samplesStore = new SamplesStore();
