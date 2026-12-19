import { expect, it } from "vitest";
import { encodeCards, decodeCards } from "../src/contracts/cards";

it("QA6 cards preserve UTF-8, Arabic marks, bidi, quotes, source and active status", () => {
  const cards = [
    "عَلَم",
    "عِلْم",
    "ا\u0653",
    "آ",
    "'plain",
    "' +1",
    "=2+2",
    " @data",
    "\ttext",
    "سلام\nHello",
  ].map((front, i) => ({
    front,
    back: 'پرچم · "flag",علم',
    tags: "fr,فارسی",
    language_id: "id",
    language_code: "ar",
    skill_id: "s",
    skill: "قراءة",
    resource_id: "r",
    resource: "کتاب",
    active: i % 2,
  }));
  const output = encodeCards(cards);
  expect(output.startsWith("\ufeff")).toBe(true);
  expect(output).toContain("'=2+2");
  expect(
    decodeCards(new TextDecoder().decode(new TextEncoder().encode(output))),
  ).toEqual(cards);
  expect(decodeCards("front,back\n'=term,نص")[0].front).toBe("'=term");
});
it("QA6 rejects malformed rows before preview", () => {
  for (const bad of [
    "front,back\nword,",
    "front,back\nword,one,two",
    "front,back,active\na,b,no",
    'front,back\n"word,a',
  ])
    expect(() => decodeCards(bad)).toThrow();
});
