/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M401F, the feedback suppressor (the M401 Noise Suppressor family; DSP (Digital Signal Processing) Modules Audit
 * 2026-12-13, 2026|59, XTM (Ward-Beck XTM console) issue 120; user, 2026-12-13: "use WBS (Ward-Beck Systems) catalogue
 * model numbers", "each deserves its own repository"). A venue PA (Public Address system), a press room, a
 * studio audience, a talkback loudspeaker or a presenter's wedge rings: it finds each howl and drops a narrow notch on
 * it (Ward-Beck-Plugin-Core inserts/src/m401f.rs, run by the Audio Tap's racks).
 *
 *   screen   red dot matrix: where the last howl was caught, in hertz
 *   NOTCHES  twelve lamps: 1 … 8 dynamic (each lets go after 30 seconds), the last row the four STATIC (set in SETUP, kept)
 *   HOWL     red: a howl caught in the last second
 *   DEPTH    how far a new notch goes down, 6 … 18 decibels (a howl that comes back deepens it 3 decibels, to 18)
 *   WIDTH    how narrow, 1/10 … 1/80 octave
 *   `SENS`   the sensitivity: how far a peak must stand over its neighbours, 6 … 24 decibels
 *   SETUP    held at sound check: the howls caught go to the static notches while one is free
 *   CLEAR    forget the dynamic notches (with SETUP lit: the static ones too)
 *   IN       the red key: in / out (out: straight through)
 */

import type { InsertFace, Panel } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its left and right columns, millimetres. */
const WIDTH = 55.49, LEFT = 14, RIGHT = 41.5;
/** the lamps' columns, and their rows: two of dynamic notches, one of static */
const COLUMNS = [9, 21.5, 34, 46.5];
const ROWS = [168.5, 160, 151.5];

const PANEL: Panel = {
  width: WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'hz', at: [WIDTH / 2, 186], width: 50 },
    { kind: 'text', at: [WIDTH / 2, 175.6], text: 'NOTCHES', size: 2.1 },
    ...ROWS.flatMap((vertical, row) => COLUMNS.map((horizontal, column) => {
      const notchNumber = row * 4 + column + 1;
      return { kind: 'led' as const, label: row < 2 ? `notch ${notchNumber} (dynamic)` : `static notch ${notchNumber - 8}`, at: [horizontal, vertical] as [number, number], colour: row < 2 ? 'green' as const : 'amber' as const, meter: `n${notchNumber}`, size: 4.2 };
    })),
    { kind: 'text', at: [WIDTH / 2, 145.4], text: 'STATIC', size: 2.0 },
    { kind: 'knob', flute: true, key: 'depth_db', label: 'DEPTH', at: [LEFT, 128], diameter: 11, minimum: 6, maximum: 18, step: 0.5, unit: 'dB', scale: [[6, '6'], [12, '12'], [18, '18']] },
    { kind: 'text', at: [LEFT, 115], text: 'DEPTH dB' },
    { kind: 'knob', flute: true, key: 'width', label: 'WIDTH', at: [RIGHT, 128], diameter: 11, minimum: 10, maximum: 80, step: 1, log: true, fmt: (value) => `1/${Math.round(value)} oct`, scale: [[10, '10'], [20, '20'], [40, '40'], [80, '80']] },
    { kind: 'text', at: [RIGHT, 115], text: 'WIDTH 1/oct' },
    { kind: 'knob', flute: true, key: 'sens_db', label: 'SENS', at: [LEFT, 100], diameter: 11, minimum: 6, maximum: 24, step: 0.5, unit: 'dB', scale: [[6, '6'], [12, '12'], [24, '24']] },
    { kind: 'text', at: [LEFT, 87], text: 'SENS dB' },
    { kind: 'led', label: 'HOWL (a howl caught in the last second)', at: [RIGHT, 102], colour: 'red', meter: 'howl', size: 4 },
    { kind: 'text', at: [RIGHT, 95.6], text: 'HOWL', size: 2.1 },
    { kind: 'push', key: 'setup', label: 'SETUP (sound check: howls go to the static notches)', at: [LEFT, 66], diameter: 9.2, colour: 'yellow' },
    { kind: 'text', at: [LEFT, 58.6], text: 'SETUP', size: 2.2 },
    { kind: 'push', key: 'clear', label: 'CLEAR (forget the dynamic notches; with SETUP: all)', at: [RIGHT, 66], diameter: 9.2, colour: 'black' },
    { kind: 'text', at: [RIGHT, 58.6], text: 'CLEAR', size: 2.2 },
    { kind: 'led', label: 'IN', at: [WIDTH / 2, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [WIDTH / 2, 46], to: [WIDTH / 2, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: suppressing)', at: [WIDTH / 2, 34], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('FBS', [WIDTH / 2, 34]),
  ],
};

/** Gives the screen's text: the last howl caught, in hertz (or kilohertz over 9999), dashes before the first. */
function howlScreenText(lastFrequency: unknown): string {
  const frequency = typeof lastFrequency === 'number' ? lastFrequency : 0;
  if (frequency <= 0) return '---- Hz';
  return frequency >= 10000 ? `${(frequency / 1000).toFixed(1)} kHz` : `${Math.round(frequency)} Hz`;
}

export const M401F: InsertFace = {
  id: 'M401F', label: 'Feedback Suppressor', groups: [], panel: PANEL,
  html: () => ({ hz: dotName(howlScreenText(0), 8, 'fbs-hz').replace('<span class="dm-name', '<span data-ir-screen="hz" data-ir-cols="8" class="dm-name') }),
  screens: (meters) => ({ hz: howlScreenText(meters?.last_hz) }),
};

/** The M401Fs of a rack (ids M401F, M401F.2 …). Why: the ECHO tab's second rack takes them as a list (src/app.ts). */
export const makeFeedbackSuppressorFaces = (count: number): InsertFace[] =>
  Array.from({ length: count }, (_, faceIndex) => ({ ...M401F, id: faceIndex ? `M401F.${faceIndex + 1}` : 'M401F' }));
