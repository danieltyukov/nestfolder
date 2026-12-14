import type { SVGProps } from 'react';

/*
 * The drawing, as data.
 *
 * The launcher and desktop icons are rendered from these same strings by
 * scripts/render-icons.mjs, and a test asserts the rendered source still
 * carries them. A mark that is redrawn in three places drifts in three places.
 */
export const NEST_MARK_PATH = {
  /**
   * A folder standing in the nest: its two sides and its tabbed top, stroked.
   * There is no bottom edge; the sides run down into the bowl and stop there.
   */
  folder: 'M7.2,16.4 L7.2,8 Q7.2,6.8 8.4,6.8 L12.6,6.8 L14.6,9 L23.6,9 Q24.8,9 24.8,10.2 L24.8,16.4',
  /**
   * The bowl, filled, with one woven gap cut through it. Two subpaths filled
   * even-odd, so the gap is a hole whatever colour sits behind the mark.
   */
  nest: 'M3.4,16 L28.6,16 C27.8,23.3 22.4,26.2 16,26.2 C9.6,26.2 4.2,23.3 3.4,16 Z M7.4,19 C12.2,20.1 19.8,20.1 24.6,19 C24.3,19.8 24,20.3 23.6,20.7 C19.3,21.6 12.7,21.6 8.4,20.7 C8,20.2 7.7,19.7 7.4,19 Z',
} as const;

export const NEST_MARK = {
  viewBox: '0 0 32 32',
  stroke: 2.2,
  ...NEST_MARK_PATH,
} as const;

export interface NestMarkProps extends Omit<SVGProps<SVGSVGElement>, 'width' | 'height'> {
  size?: number;
  /**
   * Pass null where the mark sits beside the words "Nestfolder" already: two
   * accessible names for one thing makes a screen reader say it twice.
   */
  label?: string | null;
}

/*
 * The logo: a folder held in a nest, on a 32 unit grid.
 *
 * The name, drawn. The folder is the one thing the app keeps, and the nest is
 * where it is kept: on your own devices, at home, not out in a cloud. The bowl
 * is solid so the mark still holds together at 18px, and the woven gap is what
 * makes it a nest rather than a cup once it is large enough to see.
 *
 * The same grid and the same 2.2 stroke as to-hoot's mark, so the two
 * applications read as a family.
 *
 * The woven gap closes up below about 24px and the folder's tab below about
 * 16px. Nothing in the interface draws it smaller than 18px.
 */
export function NestMark({ size = 32, label = 'Nestfolder', ...rest }: NestMarkProps) {
  const a11y =
    label === null ? { 'aria-hidden': true as const } : { role: 'img', 'aria-label': label };
  return (
    <svg viewBox={NEST_MARK.viewBox} width={size} height={size} {...a11y} {...rest}>
      <path
        d={NEST_MARK.folder}
        fill="none"
        stroke="currentColor"
        strokeWidth={NEST_MARK.stroke}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path d={NEST_MARK.nest} fill="currentColor" fillRule="evenodd" />
    </svg>
  );
}
