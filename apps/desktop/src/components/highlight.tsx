import React from "react";

// Mirrors forgetag_search::fold: one output character per input character.
const turkish: Record<string, string> = {
  ı: "i",
  İ: "i",
  I: "i",
  ş: "s",
  Ş: "s",
  ğ: "g",
  Ğ: "g",
  ç: "c",
  Ç: "c",
  ö: "o",
  Ö: "o",
  ü: "u",
  Ü: "u",
};

function foldCharacter(character: string) {
  return turkish[character] ?? Array.from(character.toLowerCase())[0] ?? character;
}

export function foldText(value: string) {
  return Array.from(value).map(foldCharacter).join("");
}

export function searchTerms(query: string) {
  return foldText(query)
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);
}

function matchRanges(characters: string[], terms: string[]) {
  const folded = characters.map(foldCharacter);
  const ranges: Array<[number, number]> = [];

  for (const term of terms) {
    const needle = Array.from(term);
    for (let start = 0; start + needle.length <= folded.length; start += 1) {
      if (needle.every((character, offset) => folded[start + offset] === character)) {
        ranges.push([start, start + needle.length]);
      }
    }
  }

  ranges.sort((left, right) => left[0] - right[0]);
  return ranges.reduce<Array<[number, number]>>((merged, range) => {
    const last = merged[merged.length - 1];
    if (last && range[0] <= last[1]) last[1] = Math.max(last[1], range[1]);
    else merged.push([range[0], range[1]]);
    return merged;
  }, []);
}

/** Marks every search term in the original spelling, so "isik" lights up "IŞIK". */
export const Highlight = React.memo(function Highlight({ text, query }: { text: string; query: string }) {
  const terms = searchTerms(query);
  if (terms.length === 0) return <>{text}</>;

  const characters = Array.from(text);
  const ranges = matchRanges(characters, terms);
  if (ranges.length === 0) return <>{text}</>;

  const parts: React.ReactNode[] = [];
  let cursor = 0;
  for (const [start, end] of ranges) {
    if (start > cursor) parts.push(characters.slice(cursor, start).join(""));
    parts.push(<mark key={start}>{characters.slice(start, end).join("")}</mark>);
    cursor = end;
  }
  if (cursor < characters.length) parts.push(characters.slice(cursor).join(""));
  return <>{parts}</>;
});
