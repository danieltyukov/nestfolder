import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { NEST_MARK, NEST_MARK_PATH } from './NestMark.js';

/*
 * The drawing is in four places and has to stay one drawing.
 *
 * `NestMark.tsx` renders it in the interface, `scripts/render-icons.mjs` renders
 * it into the desktop artwork, the browser tab and the Android launcher. The
 * two written SVGs are committed, so nothing recomputes them on a build and
 * nothing would notice if the script and the component drifted apart.
 *
 * This reads the committed files and asserts they still carry the component's
 * own constants. A change to the mark that does not reach the icons fails here
 * rather than shipping an app whose logo and launcher are different drawings.
 *
 * Substrings rather than a parse, deliberately: the point is that the exact
 * path strings survive, and a parser that normalised `M3.4,16` into `M 3.4 16`
 * would let exactly the drift this exists to catch go through.
 */

/** Resolved against this file, so the test does not care where it was run. */
const read = (relative: string): string =>
  readFileSync(new URL(relative, import.meta.url), 'utf8');

const MARKS: ReadonlyArray<readonly [string, string]> = [
  ['app/icon-source.svg', read('../../icon-source.svg')],
  ['app/public/favicon.svg', read('../../public/favicon.svg')],
];

describe.each(MARKS)('%s', (_name, svg) => {
  it('draws the folder from the same string the component does', () => {
    expect(svg).toContain(`d="${NEST_MARK_PATH.folder}"`);
  });

  it('draws the nest from the same string the component does, cut even-odd', () => {
    expect(svg).toContain(`d="${NEST_MARK_PATH.nest}"`);
    expect(svg).toContain('fill-rule="evenodd"');
  });

  it('strokes at the weight the component strokes at', () => {
    expect(svg).toContain(`stroke-width="${NEST_MARK.stroke}"`);
  });
});
