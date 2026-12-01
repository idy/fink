// node --test web/fink.test.mjs: the page reads links and writes the formula exactly as
// the handheld does (see src/share.rs, which checks the same fixture).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DEMO } from "./demo.js";
import { bounds, formula, joints, parseQuery, parseTerms, point } from "./fink.js";

const [link, fz] = readFileSync(new URL("./fixture.txt", import.meta.url), "utf8").split("\n");

test("the fixture link opens with its name and terms", () => {
  const d = parseQuery(new URL(link).search);
  assert.equal(d.name, "Cat 猫");
  assert.deepEqual(d.terms.slice(0, 4), [
    { k: 1, r: 615, phase: 173 },
    { k: -1, r: 400, phase: -42 },
    { k: 2, r: 123, phase: 5 },
    { k: 3, r: 0, phase: 0 },
  ]);
  assert.equal(d.terms.at(-1).phase, -314);
  assert.equal(formula(d.terms), fz);
  assert.equal(formula([]), "z(t) = 0");
});

test("a + decoded as a space and junk are handled", () => {
  assert.deepEqual(parseTerms("1 615 173-1+400-42"), [
    { k: 1, r: 615, phase: 173 },
    { k: -1, r: 400, phase: -42 },
  ]);
  assert.equal(parseTerms("1+2"), null);
  assert.equal(parseTerms("1+2+3a"), null);
  assert.equal(parseTerms("1++2+3"), null);
  assert.equal(parseTerms("0+2+3"), null);
  assert.equal(parseTerms("41+2+3"), null);
  assert.equal(parseQuery("?v=2&z=1+2+3"), null);
  assert.equal(parseQuery("?v=1&z="), null);
});

test("the chain ends on the curve inside its bounds", () => {
  const { terms } = parseQuery(new URL(link).search);
  const b = bounds(terms, 6);
  for (const t of [0, 1, 2.5, 4]) {
    const [x, y] = point(terms, 6, t);
    assert.deepEqual(joints(terms, 6, t).at(-1), [x, y]);
    assert.ok(x > b.x0 && x < b.x1 && y > b.y0 && y < b.y1);
  }
});

test("the demo heart is the classic parametric heart", () => {
  const { terms } = parseQuery(DEMO);
  for (const t of [0, 1, 2, Math.PI, 4.5]) {
    const [x, y] = point(terms, terms.length, t);
    const hx = 6 * 16 * Math.sin(t) ** 3;
    const hy = 6 * (13 * Math.cos(t) - 5 * Math.cos(2 * t) - 2 * Math.cos(3 * t) - Math.cos(4 * t));
    assert.ok(Math.hypot(x - hx, y - hy) < 1, `${t}: ${x},${y} vs ${hx},${hy}`);
  }
});
