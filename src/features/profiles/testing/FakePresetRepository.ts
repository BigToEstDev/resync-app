import type { Preset } from "../domain/Preset";
import { ProfileFailure } from "../domain/ProfileFailure";
import type { PresetRepository } from "../domain/PresetRepository";

export function preset(id: string): Preset {
  return { id, name: `Preset ${id}`, createdAt: "2026-11-20T00:00:00Z" };
}

/** The presets in memory, with the rules of the core that the UI relies on. For tests. */
export class FakePresetRepository implements PresetRepository {
  active: string | null = null;
  private nextId = 100;

  constructor(public presets: Preset[] = [preset("default")]) {}

  list = async () => [...this.presets];
  getActive = async () => this.active;
  setActive = async (id: string) => {
    this.active = id;
  };

  create = async (name: string) => {
    this.ensureFree(name);
    const created = { ...preset(String(this.nextId++)), name: name.trim() };
    this.presets.push(created);
    return created;
  };

  rename = async (id: string, name: string) => {
    this.ensureFree(name, id);
    const index = this.presets.findIndex((p) => p.id === id);
    if (index < 0) throw new ProfileFailure("notFound");
    this.presets[index] = { ...this.presets[index], name: name.trim() };
    return this.presets[index];
  };

  delete = async (id: string) => {
    if (!this.presets.some((p) => p.id === id)) throw new ProfileFailure("notFound");
    if (this.presets.length <= 1) throw new ProfileFailure("lastPreset");
    this.presets = this.presets.filter((p) => p.id !== id);
  };

  private ensureFree(name: string, except?: string): void {
    const wanted = name.trim().toLowerCase();
    if (this.presets.some((p) => p.id !== except && p.name.toLowerCase() === wanted)) {
      throw new ProfileFailure("duplicateName");
    }
  }
}
