// Whether a move's loop plays it back to its first state. It imports nothing, so a script holds it
// to its rule without a browser (`scripts/back-test.ts`).

/**
 * Whether the loop plays `name` back, from the move's `back`, whether reduce motion's tracks are
 * playing, and whether two of the tracks playing share a property on one target (`leads`).
 * Played back, a later track on a property would go back before the earlier one it follows has, so
 * such a move is refused; reduce motion's fade out and back in round a change shares its opacity,
 * and played backwards it shows the same thing, so that loop cuts back and loses nothing.
 */
export function playsBack(name: string, back: "plays" | "cuts", reduced: boolean, shared: boolean): boolean {
  if (back === "cuts") return false;
  if (!shared) return true;
  if (reduced) return false;
  throw new Error(`${name} plays back, so no two of its tracks may share a property`);
}
