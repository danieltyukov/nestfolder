import './Wordmark.css';

export interface WordmarkProps {
  className?: string;
}

/*
 * "Nestfolder", as one lockup.
 *
 * A weight step and nothing else: "Nest" in the semibold, "folder" in the
 * regular, one word, one size, one colour. The step is what keeps the single
 * word readable as the two words it is made of rather than a run of letters.
 *
 * Built from real characters rather than a picture of them, so the name stays
 * selectable, searchable, and read by a screen reader as "Nestfolder".
 */
export function Wordmark({ className }: WordmarkProps) {
  return (
    <span className={className === undefined ? 'wordmark' : `wordmark ${className}`}>
      Nest<span className="wordmark-tail">folder</span>
    </span>
  );
}
