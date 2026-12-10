/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The PRE-MIX rack's client: the TAP runs the mixing (PreMix.WBSps.ca/rust, /api/premix). Two M457 4×2 pre-mixers, each four
 * inputs (SENSITIVITY, MIXER LEVEL, A / B) onto its two summing buses, and the M457A master summing them: per channel
 * MIX or EXTERNAL, MASTER LEVEL. Every bus N channels (the widest input feeding it).
 *
 * Polled ten times a second while the rack shows; a change is shown at once and sent, the next poll has the TAP's word.
 */

import { ShownTimer } from '../../src/modules/visible-loop';

const DAEMON = 'http://localhost:8467';

export interface PreIn { flow: string; label: string; sens_db: number; level_db: number; a: boolean; b: boolean; dbfs: number[] }
export interface Mixer { id: string; inputs: PreIn[]; out_a: string; out_b: string; a_dbfs: number[]; b_dbfs: number[]; channels: number; error: string }
export interface MasterCh { source: 'mix' | 'ext'; ext: string; ext_label: string; level_db: number; dbfs: number[]; out_flow: string; out_label: string }
export interface PreMix { mixers: Record<string, Mixer>; master: { a: MasterCh; b: MasterCh } }

export const MIXERS = ['M457', 'M457.2'];
/** the rack's own outputs: an input may not take them */
export const OWN = ['wbs-premix-m457-a', 'wbs-premix-m457-b', 'wbs-premix-m457-2-a', 'wbs-premix-m457-2-b', 'wbs-premix-master-a', 'wbs-premix-master-b'];

const freshIn = (): PreIn => ({ flow: '', label: '', sens_db: 0, level_db: 0, a: true, b: false, dbfs: [] });
const freshMixer = (id: string): Mixer => ({ id, inputs: [0, 1, 2, 3].map(freshIn), out_a: '', out_b: '', a_dbfs: [], b_dbfs: [], channels: 0, error: '' });
const freshCh = (): MasterCh => ({ source: 'mix', ext: '', ext_label: '', level_db: 0, dbfs: [], out_flow: '', out_label: '' });

class PreMixClient {
  s: PreMix = { mixers: {}, master: { a: freshCh(), b: freshCh() } };
  online = false;
  stamp = 0;
  private listeners = new Set<() => void>();
  private shape = '';
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;

  onChange(cb: () => void): void { this.listeners.add(cb); }
  private emit(): void { this.listeners.forEach((cb) => cb()); }
  watch(el: Element): void { this.timer.watch(el); }

  mixer(id: string): Mixer { return this.s.mixers[id] ?? freshMixer(id); }

  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const d = await (await fetch(`${DAEMON}/api/premix`, { cache: 'no-store' })).json();
      this.s = { mixers: d.mixers ?? {}, master: d.master ?? { a: freshCh(), b: freshCh() } };
      this.online = true;
      this.stamp++;
    } catch {
      if (this.online) { this.online = false; this.stamp++; this.shape = ''; this.emit(); }
      else if (!this.shape) { this.shape = 'off'; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    // drawn again when anything but the meters changed
    const shape = JSON.stringify([Object.values(this.s.mixers).map((m) => [m.inputs.map((i) => [i.flow, i.label, i.sens_db, i.level_db, i.a, i.b]), m.error]),
      (['a', 'b'] as const).map((k) => { const c = this.s.master[k]; return [c.source, c.ext, c.ext_label, c.level_db]; })]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** Send a change ({id, input, …} or {id: 'M457A', ch, …}); shown at once. */
  set(body: Record<string, unknown>): void {
    if (!this.online) return;
    if (body.id === 'M457A') Object.assign(this.s.master[body.ch as 'a' | 'b'], body);
    else {
      const m = (this.s.mixers[body.id as string] ??= freshMixer(body.id as string));
      Object.assign(m.inputs[(body.input as number) - 1], body);
    }
    this.stamp++;
    void fetch(`${DAEMON}/api/premix`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .catch(() => {})
      .finally(() => { this.shape = ''; void this.poll(); });
  }
}

export const premix = new PreMixClient();

/** The buses' names, A and B: the user's, on yellow (user, 2026-12-06: "channel A and B should be Yellow namable and
 *  when named then channels inherit the bus name"); kept in this browser */
const BUS_KEY = 'xtm.premix.bus';
export const BUS_NAMES: Record<string, string> = (() => { try { return JSON.parse(localStorage.getItem(BUS_KEY) || '{}'); } catch { return {}; } })();
export const busName = (ch: 'a' | 'b') => (BUS_NAMES[ch] || ch).toUpperCase();
export const setBusName = (ch: 'a' | 'b', v: string) => {
  if (v) BUS_NAMES[ch] = v; else delete BUS_NAMES[ch];
  try { localStorage.setItem(BUS_KEY, JSON.stringify(BUS_NAMES)); } catch {}
};
