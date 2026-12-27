// Holds when a move's loop plays it back (`src/site/back.ts`) to its rule, case by case:
//
//   node scripts/back-test.ts
//
// It fails naming every case that disagrees.

import { playsBack } from "../src/site/back.ts";

interface Case {
  /** What it checks, as a sentence. */
  readonly name: string;
  /** What the loop does: plays back, cuts back, or refuses the move with this message. */
  readonly expect: boolean | string;
  readonly back: "plays" | "cuts";
  readonly reduced: boolean;
  readonly shared: boolean;
}

const cases: Case[] = [
  { name: "reduce motion's fade out and back in round a change cuts back", expect: false, back: "plays", reduced: true, shared: true },
  { name: "reduce motion's tracks on properties of their own still play back", expect: true, back: "plays", reduced: true, shared: false },
  { name: "the move's own tracks on properties of their own play back", expect: true, back: "plays", reduced: false, shared: false },
  { name: "the move's own tracks sharing a property are refused", expect: "Shape plays back, so no two of its tracks may share a property", back: "plays", reduced: false, shared: true },
  { name: "a move that cuts back cuts back, sharing or not", expect: false, back: "cuts", reduced: false, shared: true },
];

const failed: string[] = [];
for (const each of cases) {
  let got: boolean | string;
  try {
    got = playsBack("Shape", each.back, each.reduced, each.shared);
  } catch (error) {
    got = (error as Error).message;
  }
  if (got !== each.expect) failed.push(`${each.name}: got ${JSON.stringify(got)}, not ${JSON.stringify(each.expect)}`);
}
for (const line of failed) console.error(`back-test: ${line}`);
if (failed.length > 0) process.exit(1);
console.log(`back-test: ${cases.length} cases as the rule says`);
