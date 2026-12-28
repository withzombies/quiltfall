import assert from "node:assert/strict";
import { test } from "node:test";
import {
  canPlace,
  catSupply,
  poolCounts,
  acceptSnapshot,
  turnMessage,
  cellLabel,
  decisionPlayer,
  replayFrames,
} from "../web/state.mjs";

const snapshot = (revision = 1) => ({
  you: 0,
  game: {
    id: "game",
    revision,
    players: [{ name: "Ryan" }, { name: "GF" }],
    state: {
      turn: 0,
      phase: { type: "placement" },
      pieces: [
        { id: 0, owner: 0, kind: "kitten", pos: null },
        { id: 1, owner: 0, kind: "cat", pos: null },
        { id: 8, owner: 1, kind: "kitten", pos: { x: 2, y: 2 } },
      ],
    },
  },
  effects: [],
});

test("the F4 graduation creates one cat and brings two adults back", () => {
  const before = {
    pieces: [
      { id: 0, owner: 0, kind: "cat", pos: { x: 5, y: 2 } },
      { id: 2, owner: 0, kind: "kitten", pos: null },
      { id: 5, owner: 0, kind: "cat", pos: { x: 5, y: 4 } },
      { id: 8, owner: 1, kind: "cat", pos: null },
      { id: 10, owner: 1, kind: "kitten", pos: { x: 5, y: 1 } },
    ],
  };
  const after = {
    pieces: before.pieces.map((p) =>
      p.owner === 0 ? { ...p, pos: null, kind: "cat" } : p,
    ),
  };
  assert.deepEqual(catSupply(before, after, 0), {
    promoted: 1,
    returned: 2,
    reserve: 3,
    active: 0,
  });
  assert.deepEqual(catSupply(before, after, 1), {
    promoted: 0,
    returned: 0,
    reserve: 1,
    active: 0,
  });
});

test("an opposing graduation can remove two active cats and add a new one", () => {
  const before = {
    pieces: [
      { id: 8, owner: 1, kind: "cat", pos: { x: 3, y: 5 } },
      { id: 9, owner: 1, kind: "kitten", pos: { x: 3, y: 4 } },
      { id: 11, owner: 1, kind: "cat", pos: { x: 3, y: 2 } },
      { id: 12, owner: 1, kind: "cat", pos: { x: 3, y: 1 } },
      { id: 13, owner: 1, kind: "cat", pos: { x: 5, y: 2 } },
      { id: 14, owner: 1, kind: "cat", pos: null },
      { id: 15, owner: 1, kind: "cat", pos: null },
    ],
  };
  const after = {
    pieces: before.pieces.map((p) =>
      [9, 11, 13].includes(p.id)
        ? { ...p, pos: null, kind: "cat" }
        : p.id === 12
          ? { ...p, pos: { x: 4, y: 1 } }
          : p,
    ),
  };
  assert.deepEqual(catSupply(before, after, 1), {
    promoted: 1,
    returned: 2,
    reserve: 5,
    active: 2,
  });
});

test("only the active player can place an available piece on an empty square", () => {
  const s = snapshot();
  assert.equal(canPlace(s, "kitten", 0, 0), true);
  assert.equal(canPlace(s, "cat", 0, 0), true);
  assert.equal(canPlace(s, "kitten", 2, 2), false);
  s.game.state.turn = 1;
  assert.equal(canPlace(s, "kitten", 0, 0), false);
  s.game.state.turn = 0;
  s.game.state.phase.type = "graduation";
  assert.equal(canPlace(s, "kitten", 0, 0), false);
});

test("waiting games and finished games block placement", () => {
  const s = snapshot();
  s.game.players.pop();
  assert.equal(canPlace(s, "kitten", 0, 0), false);
  s.game.players.push({ name: "GF" });
  s.game.state.phase = { type: "finished", winner: 0 };
  assert.equal(canPlace(s, "kitten", 0, 0), false);
  assert.equal(canPlace(null, "kitten", 0, 0), false);
});

test("pool counts exclude pieces on the bed and distinguish kittens and cats", () => {
  assert.deepEqual(poolCounts(snapshot(), 0), { kitten: 1, cat: 1 });
  assert.deepEqual(poolCounts(snapshot(), 1), { kitten: 0, cat: 0 });
});

test("duplicate and out of order snapshots cannot rewind the board", () => {
  const current = snapshot(5);
  assert.equal(acceptSnapshot(current, snapshot(4)), false);
  assert.equal(acceptSnapshot(current, snapshot(5)), false);
  assert.equal(acceptSnapshot(current, snapshot(6)), true);
  assert.equal(acceptSnapshot(null, current), true);
  const other = snapshot(1);
  other.game.id = "new";
  assert.equal(acceptSnapshot(current, other), true);
});

test("status explains turn, graduation, waiting and winner", () => {
  const s = snapshot();
  assert.match(turnMessage(s), /Your turn/);
  s.game.state.turn = 1;
  assert.match(turnMessage(s), /GF/);
  s.game.state.phase.type = "graduation";
  s.game.state.phase.options = [[0], [1]];
  s.game.state.turn = 0;
  assert.match(turnMessage(s), /Choose/);
  s.game.state.phase = { type: "finished", winner: 1 };
  assert.match(turnMessage(s), /GF wins/);
  s.game.players.pop();
  assert.match(turnMessage(s), /Waiting/);
});

test("opponent graduation status follows the piece owner before their placement", () => {
  const s = snapshot();
  s.game.state.pieces.push(
    { id: 9, owner: 1, kind: "kitten", pos: { x: 3, y: 2 } },
    { id: 10, owner: 1, kind: "cat", pos: { x: 4, y: 2 } },
    { id: 11, owner: 1, kind: "kitten", pos: { x: 5, y: 2 } },
  );
  s.game.state.phase = {
    type: "graduation",
    options: [
      [8, 9, 10],
      [9, 10, 11],
    ],
  };
  assert.match(turnMessage(s), /GF is choosing a graduation/);
  assert.equal(decisionPlayer(s), 1);
  assert.equal(canPlace(s, "kitten", 0, 0), false);
  s.you = 1;
  assert.match(turnMessage(s), /Choose pieces to graduate/);
  assert.equal(canPlace(s, "kitten", 0, 0), false);
  s.game.state.turn = 1;
  s.game.state.phase = { type: "placement" };
  assert.equal(decisionPlayer(s), 1);
  assert.match(turnMessage(s), /Your turn/);
});

test("board cells have useful coordinate and piece labels", () => {
  assert.match(cellLabel(snapshot(), 2, 2), /C3.*GF.*kitten/);
  assert.match(cellLabel(snapshot(), 0, 0), /A1.*Empty/);
});

test("replay frames preserve phase order, simultaneous nudges, kinds and the input", () => {
  const before = snapshot().game.state;
  before.pieces[1].kind = "kitten";
  before.pieces[1].pos = { x: 4, y: 2 };
  const afterPlacement = structuredClone(before);
  afterPlacement.move_count = 1;
  afterPlacement.pieces[0].pos = { x: 3, y: 2 };
  afterPlacement.pieces[2].pos = null;
  afterPlacement.pieces[1].pos = { x: 5, y: 2 };
  afterPlacement.phase = { type: "graduation", options: [[0], [1]] };
  const graduated = structuredClone(afterPlacement);
  graduated.pieces[0].pos = null;
  graduated.pieces[0].kind = "cat";
  graduated.phase = { type: "placement" };
  graduated.turn = 1;
  const recording = {
    before,
    steps: [
      {
        state: afterPlacement,
        effects: [
          {
            piece: 0,
            from: null,
            to: { x: 3, y: 2 },
            kind: "kitten",
            motion: "place",
          },
          {
            piece: 8,
            from: { x: 2, y: 2 },
            to: null,
            kind: "kitten",
            motion: "nudge",
          },
          {
            piece: 1,
            from: { x: 4, y: 2 },
            to: { x: 5, y: 2 },
            kind: "kitten",
            motion: "nudge",
          },
        ],
      },
      {
        state: graduated,
        effects: [
          {
            piece: 0,
            from: { x: 3, y: 2 },
            to: null,
            kind: "cat",
            motion: "graduate",
          },
        ],
      },
    ],
  };
  const original = structuredClone(recording);
  const frames = replayFrames(recording);
  assert.deepEqual(
    frames.map((frame) => frame.label),
    ["Before the move", "Placement", "Nudges", "Graduation"],
  );
  assert.equal(frames[1].state.pieces[0].kind, "kitten");
  assert.deepEqual(frames[1].state.pieces[2].pos, { x: 2, y: 2 });
  assert.equal(frames[2].state.pieces[2].pos, null);
  assert.deepEqual(frames[1].state.pieces[1].pos, { x: 4, y: 2 });
  assert.deepEqual(frames[2].state.pieces[1].pos, { x: 5, y: 2 });
  assert.deepEqual(frames.at(-1).state, graduated);
  assert.deepEqual(recording, original);
  frames[0].state.pieces[0].kind = "cat";
  assert.equal(recording.before.pieces[0].kind, "kitten");
  assert.equal(frames[1].state.pieces[0].kind, "kitten");
  assert.deepEqual(replayFrames(null), []);
});
