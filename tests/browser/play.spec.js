import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { execFileSync } from "node:child_process";

async function createPair(
  browser,
  { hostName = "Roo", guestName = "Bean" } = {},
) {
  const hostContext = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
  });
  const guestContext = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
  });
  const host = await hostContext.newPage();
  const guest = await guestContext.newPage();
  const errors = [];
  host.on("pageerror", (error) => errors.push(error.message));
  guest.on("pageerror", (error) => errors.push(error.message));
  await host.goto("/");
  await host.getByLabel("Your name").fill(hostName);
  await host.getByRole("button", { name: "Start a game" }).click();
  await expect(
    host.getByRole("heading", { name: "Waiting for your partner…" }),
  ).toBeVisible();
  const url = host.url();
  await guest.goto(await host.getByLabel("Invite link").inputValue());
  await guest.getByLabel("Your name").fill(guestName);
  await guest.getByRole("button", { name: "Join the quilt" }).click();
  await expect(host.locator("#connection")).toContainText("Connected");
  await expect(guest.locator("#connection")).toContainText("Connected");
  await expect(host.locator(".players")).toContainText("Bean");
  const id = url.split("/").at(-1);
  return { host, guest, hostContext, guestContext, id, errors };
}

test("long player names fit a 320px board without horizontal scrolling", async ({
  browser,
}) => {
  const a = await browser.newContext({ viewport: { width: 320, height: 780 } });
  const b = await browser.newContext({ viewport: { width: 320, height: 780 } });
  const host = await a.newPage();
  const guest = await b.newPage();
  const name = "W".repeat(32);
  await host.goto("/");
  await host.getByLabel("Your name").fill(name);
  await host.getByRole("button", { name: "Start a game" }).click();
  await expect(
    host.getByRole("heading", { name: "Waiting for your partner…" }),
  ).toBeVisible();
  await guest.goto(await host.getByLabel("Invite link").inputValue());
  await guest.getByLabel("Your name").fill(name);
  await guest.getByRole("button", { name: "Join the quilt" }).click();
  await expect(host.locator("#connection")).toContainText("Connected");
  await expect(guest.locator("#connection")).toContainText("Connected");
  for (const page of [host, guest]) {
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth <= 320),
    ).toBe(true);
    expect(
      (await page.locator(".square").first().boundingBox()).width,
    ).toBeGreaterThanOrEqual(44);
  }
  await host.getByRole("button", { name: "Resign this game" }).click();
  await host.getByRole("button", { name: "Resign", exact: true }).click();
  await expect(host.locator(".result-card")).toBeVisible();
  expect(
    await host.evaluate(() => document.documentElement.scrollWidth <= 320),
  ).toBe(true);
  await host.getByRole("link", { name: "Your games" }).click();
  await host.getByRole("tab", { name: "Past games" }).click();
  expect(
    await host.evaluate(() => document.documentElement.scrollWidth <= 320),
  ).toBe(true);
  await a.close();
  await b.close();
});

test("two phones play, reconnect, resign and see saved results", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  const { host, guest, id, errors } = pair;
  const snapshot = await (await host.request.get(`/api/games/${id}`)).json();
  const first = snapshot.game.state.turn === 0 ? host : guest;
  const second = first === host ? guest : host;
  await first.getByRole("button", { name: "C3: Empty", exact: true }).click();
  await expect(second.locator(".board-footnote")).toContainText("MOVE 1");
  await second.getByRole("button", { name: "D3: Empty", exact: true }).click();
  await expect(first.locator(".board-footnote")).toContainText("MOVE 2");
  await expect(
    first.getByRole("button", { name: /B3:.*kitten/ }),
  ).toBeVisible();
  const before = await (await host.request.get(`/api/games/${id}`)).json();
  const other = await (await guest.request.get(`/api/games/${id}`)).json();
  expect(before.game).toEqual(other.game);
  expect(before.game.state.move_count).toBe(2);
  await expect(host.locator("#app")).toHaveAttribute("aria-busy", "false");
  expect((await new AxeBuilder({ page: host }).analyze()).violations).toEqual(
    [],
  );
  await host.screenshot({
    path: `test-results/${testInfo.project.name}-board.png`,
    fullPage: true,
  });
  expect(
    await host.evaluate(
      (width) => document.documentElement.scrollWidth <= width,
      host.viewportSize().width,
    ),
  ).toBe(true);
  const square = await host.locator(".square").first().boundingBox();
  expect(square.width).toBeGreaterThanOrEqual(44);
  await host.reload();
  await expect(host.locator(".board-footnote")).toContainText("MOVE 2");
  await pair.guestContext.setOffline(true);
  await expect(guest.locator("#connection")).toContainText("Offline");
  await pair.guestContext.setOffline(false);
  await expect(guest.locator("#connection")).toContainText("Connected");
  await guest.getByRole("button", { name: "Resign this game" }).click();
  await guest
    .getByRole("button", { name: "Keep playing", exact: true })
    .click();
  await expect(guest.locator(".result-card")).toHaveCount(0);
  await guest.getByRole("button", { name: "Resign this game" }).click();
  await guest.getByRole("button", { name: "Resign", exact: true }).click();
  await expect(
    host.getByRole("heading", { name: "You won the quilt!" }),
  ).toBeVisible();
  await expect(host.locator(".result-card")).toHaveClass(/animate__bounceIn/);
  await host.getByRole("link", { name: "Your games" }).click();
  await expect(
    host.locator(".stat").filter({ hasText: "Wins" }).locator("strong"),
  ).toHaveText("1");
  await host.getByRole("tab", { name: "Past games" }).click();
  await expect(host.locator(".game-row")).toContainText("Bean");
  await expect(host.locator(".game-row")).toContainText("You won");
  expect(errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("graduation choices highlight one group and persist after refresh", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  const { host, guest, id } = pair;
  const snapshot = await (await host.request.get(`/api/games/${id}`)).json();
  const state = snapshot.game.state;
  state.turn = 0;
  for (let i = 0; i < 4; i++) state.pieces[i].pos = { x: i, y: 0 };
  // Fixture is confined to the isolated browser-test SQLite database.
  execFileSync("python3", [
    "-c",
    'import sqlite3,sys; c=sqlite3.connect("target/browser-data/quiltfall.db"); c.execute("UPDATE games SET state=?,last_move=NULL,revision=revision+1 WHERE id=?", (sys.argv[2],sys.argv[1])); c.commit()',
    id,
    JSON.stringify(state),
  ]);
  await host.reload();
  await host.getByRole("button", { name: "F6: Empty", exact: true }).click();
  await expect(
    host.getByRole("heading", { name: "Choose pieces to graduate" }),
  ).toBeVisible();
  await expect(host.locator(".option")).toHaveCount(2);
  await expect(host.locator(".square.chosen")).toHaveCount(3);
  await host.reload();
  await expect(host.locator(".option")).toHaveCount(2);
  await host
    .getByRole("button", { name: "Graduate B1 · C1 · D1", exact: true })
    .click();
  await host.getByRole("button", { name: "Confirm selection" }).click();
  await expect(guest.locator(".owner-0.player-card")).toContainText(
    "3 cats in pool",
  );
  await expect(host.locator(".graduation")).toHaveCount(0);
  const after = await (await host.request.get(`/api/games/${id}`)).json();
  expect(after.game.state.turn).toBe(1);
  expect(
    after.game.state.pieces.filter(
      (p) => p.owner === 0 && p.kind === "cat" && !p.pos,
    ),
  ).toHaveLength(3);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("design fits narrow screens, loads art, and respects reduced motion", async ({
  page,
}, testInfo) => {
  await page.setViewportSize({ width: 320, height: 780 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  await expect(
    page.getByRole("button", { name: "Start a game" }),
  ).toBeVisible();
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth <= 320),
  ).toBe(true);
  expect(
    await page
      .locator(".hero-art")
      .evaluate((img) => img.complete && img.naturalWidth > 0),
  ).toBe(true);
  expect(
    await page
      .locator(".hero-art")
      .evaluate((img) => getComputedStyle(img).animationName),
  ).toBe("none");
  const violations = (await new AxeBuilder({ page }).analyze()).violations;
  expect(violations).toEqual([]);
  await page.screenshot({
    path: `test-results/${testInfo.project.name}-home-narrow.png`,
    fullPage: true,
  });
  await page.getByRole("button", { name: "How to play" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.getByRole("button", { name: "Close rules" }).click();
});

// Pause real native animations so assertions inspect their intermediate frames.
async function inspectMotion(page) {
  await page.evaluate(() => {
    window.motionLog = [];
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...args) {
      const animation = animate.apply(this, args);
      if (this.matches(".piece")) {
        animation.pause();
        window.motionLog.push({ animation, node: this });
      }
      return animation;
    };
  });
}

async function finishMotion(page, index) {
  await page.evaluate((i) => window.motionLog[i].animation.finish(), index);
}

test("quilt alternates ice and dusty blue without striped columns", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  const colors = await pair.host
    .locator(".square")
    .evaluateAll((nodes) =>
      nodes.map((node) => getComputedStyle(node).backgroundColor),
    );
  expect([...new Set(colors)]).toEqual([
    "rgb(231, 238, 243)",
    "rgb(185, 206, 222)",
  ]);
  for (let y = 0; y < 6; y++) {
    for (let x = 0; x < 6; x++)
      expect(colors[y * 6 + x]).toBe(colors[(x + y) % 2]);
  }
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("cat silhouettes are clearly taller than kittens on narrow quilts", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  try {
    await seedBoard(pair, (state) => {
      for (const owner of [0, 1]) {
        const offset = owner * 8;
        for (let i = 0; i < 4; i++) {
          state.pieces[offset + i].kind = i % 2 ? "cat" : "kitten";
          state.pieces[offset + i].pos = {
            x: 1 + owner * 2 + (i % 2),
            y: 1 + owner * 2 + Math.floor(i / 2),
          };
        }
        state.pieces[offset + 4].kind = "cat";
      }
    });
    for (const width of [320, 390]) {
      await pair.host.setViewportSize({ width, height: 844 });
      for (const owner of [0, 1]) {
        const heights = { kitten: [], cat: [] };
        for (let i = 0; i < 4; i++) {
          const kind = i % 2 ? "cat" : "kitten";
          const x = 1 + owner * 2 + (i % 2);
          const y = 1 + owner * 2 + Math.floor(i / 2);
          const square = pair.host.locator(`[data-x="${x}"][data-y="${y}"]`);
          await expect(square).toHaveAccessibleName(
            new RegExp(`${owner ? "Bean" : "Roo"}.*${kind}`),
          );
          const img = pair.host.locator(
            `.piece[data-piece="${owner * 8 + i}"] img`,
          );
          await expect(img).toHaveAttribute(
            "src",
            kind === "cat" ? "/adult.svg" : "/cat.svg",
          );
          const height = await img.evaluate(async (image) => {
            await image.decode();
            const canvas = document.createElement("canvas");
            canvas.width = canvas.height = 100;
            const context = canvas.getContext("2d");
            context.filter = getComputedStyle(image).filter;
            context.drawImage(image, 0, 0, 100, 100);
            const pixels = context.getImageData(0, 0, 100, 100).data;
            let top = 100;
            let bottom = -1;
            for (let y = 0; y < 100; y++) {
              for (let x = 0; x < 100; x++) {
                if (pixels[(y * 100 + x) * 4 + 3] >= 128) {
                  top = Math.min(top, y);
                  bottom = Math.max(bottom, y);
                }
              }
            }
            return bottom - top + 1;
          });
          expect(height).toBeGreaterThan(0);
          heights[kind].push(height);
          const cell = await square.boundingBox();
          const art = await img.boundingBox();
          expect(art.x).toBeGreaterThanOrEqual(cell.x);
          expect(art.y).toBeGreaterThanOrEqual(cell.y);
          expect(art.x + art.width).toBeLessThanOrEqual(cell.x + cell.width);
          expect(art.y + art.height).toBeLessThanOrEqual(cell.y + cell.height);
        }
        expect(
          Math.min(...heights.cat) / Math.max(...heights.kitten),
        ).toBeGreaterThanOrEqual(1.35);
      }
      expect(
        await pair.host.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      ).toBe(true);
      await pair.host.screenshot({
        path: `test-results/${testInfo.project.name}-piece-silhouettes-${width}.png`,
        fullPage: true,
      });
      await pair.host.locator(".quilt").evaluate((node) => {
        node.style.filter = "grayscale(1)";
      });
      await pair.host.screenshot({
        path: `test-results/${testInfo.project.name}-piece-silhouettes-${width}-grayscale.png`,
        fullPage: true,
      });
      await pair.host.locator(".quilt").evaluate((node) => {
        node.style.removeProperty("filter");
      });
    }
    expect(pair.errors).toEqual([]);
  } finally {
    await pair.hostContext.close();
    await pair.guestContext.close();
  }
});

test("placement lands and rebounds before a neighbor hops on both phones", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  const snapshot = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  const first = snapshot.game.state.turn === 0 ? pair.host : pair.guest;
  const second = first === pair.host ? pair.guest : pair.host;
  for (const page of [first, second]) await inspectMotion(page);
  await first.getByRole("button", { name: "C3: Empty", exact: true }).click();
  for (const page of [first, second]) {
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(1);
    expect(
      await page.evaluate(
        () => window.motionLog[0].animation.effect.getTiming().duration,
      ),
    ).toBe(650);
    const cell = await page.locator('[data-x="2"][data-y="2"]').boundingBox();
    const initial = await page.evaluate(
      () => window.motionLog[0].node.getBoundingClientRect().y,
    );
    expect(initial).toBeLessThan(cell.y - cell.height / 2);
    await page.evaluate(() => {
      window.motionLog[0].animation.currentTime = 650 * 0.42;
    });
    const landing = await page.evaluate(
      () => window.motionLog[0].node.getBoundingClientRect().height,
    );
    expect(landing).toBeLessThan(cell.height);
    await page.evaluate(() => {
      window.motionLog[0].animation.currentTime = 650 * 0.65;
    });
    const rebound = await page.evaluate(
      () => window.motionLog[0].node.getBoundingClientRect().y,
    );
    expect(rebound).toBeLessThan(cell.y - 5);
    await expect(page.locator(".square.available:enabled")).toHaveCount(0);
    await finishMotion(page, 0);
    await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
  }
  await second.getByRole("button", { name: "D3: Empty", exact: true }).click();
  for (const page of [first, second]) {
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(2);
    // The old kitten remains on C3 until the newcomer has landed.
    expect(
      await page.evaluate(() => window.motionLog[0].node.isConnected),
    ).toBe(true);
    await finishMotion(page, 1);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(3);
    expect(
      await page.evaluate(
        () => window.motionLog[2].animation.effect.getTiming().duration,
      ),
    ).toBe(750);
    await page.evaluate(() => {
      window.motionLog[2].animation.currentTime = 750 * 0.4;
    });
    const moving = await page.evaluate(() =>
      window.motionLog[2].node.getBoundingClientRect().toJSON(),
    );
    const start = await page.locator('[data-x="2"][data-y="2"]').boundingBox();
    const end = await page.locator('[data-x="1"][data-y="2"]').boundingBox();
    expect(moving.x).toBeLessThan(start.x);
    expect(moving.x).toBeGreaterThan(end.x);
    expect(moving.y).toBeLessThan(start.y - 5);
    await finishMotion(page, 2);
    await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
    expect(await page.evaluate(() => window.motionLog.length)).toBe(3);
    await expect(
      page.getByRole("button", { name: /B3:.*kitten/ }),
    ).toBeVisible();
  }
  const a = await (await first.request.get(`/api/games/${pair.id}`)).json();
  const b = await (await second.request.get(`/api/games/${pair.id}`)).json();
  expect(a.game).toEqual(b.game);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

async function seedBoard(pair, setup) {
  const snapshot = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  const state = snapshot.game.state;
  state.turn = 0;
  state.phase = { type: "placement" };
  state.move_count = 0;
  for (const piece of state.pieces) {
    piece.pos = null;
    piece.kind = "kitten";
  }
  setup(state);
  execFileSync("python3", [
    "-c",
    'import sqlite3,sys; c=sqlite3.connect("target/browser-data/quiltfall.db"); c.execute("UPDATE games SET state=?,last_move=NULL,revision=revision+1 WHERE id=?", (sys.argv[2],sys.argv[1])); c.commit()',
    pair.id,
    JSON.stringify(state),
  ]);
  for (const page of [pair.host, pair.guest]) {
    await page.reload();
    await expect(page.locator("#connection")).toContainText("Connected");
  }
}

// Freeze the turn timer before loading the board. CSS animations still use
// the browser's native timeline, so we can seek their actual poses.
async function seedIdleBoard(pair) {
  for (const page of [pair.host, pair.guest]) {
    await page.clock.install({ time: 1000 });
    await page.clock.pauseAt(60_000);
  }
  await seedBoard(pair, (state) => {
    state.pieces[0].pos = { x: 0, y: 0 };
    state.pieces[1].kind = "cat";
    state.pieces[8].kind = "cat";
    state.pieces[8].pos = { x: 5, y: 5 };
  });
}

function dancingCats(page) {
  return page
    .locator(".piece img")
    .evaluateAll(
      (imgs) => imgs.filter((img) => img.getAnimations().length).length,
    );
}

test("cats dance more as either player thinks and settle on the next move", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  const { host, guest } = pair;
  try {
    await seedIdleBoard(pair);
    for (const page of [host, guest]) {
      await page.clock.fastForward(6000);
      expect(await dancingCats(page)).toBe(0);
      if (page === host) await page.locator('[data-kind="cat"]').click();
      let previous;
      for (const elapsed of [4000, 10000, 10000]) {
        await page.clock.fastForward(elapsed);
        expect(await dancingCats(page)).toBe(2);
        const poses = await page.locator(".piece img").evaluateAll((imgs) =>
          imgs.map((img) => {
            const [dance] = img.getAnimations();
            const { duration, delay } = dance.effect.getTiming();
            dance.pause();
            dance.currentTime = delay + duration / 4;
            const pose = new DOMMatrix(getComputedStyle(img).transform);
            return { duration, lean: Math.abs(pose.b), lift: -pose.f };
          }),
        );
        for (const [i, pose] of poses.entries()) {
          expect(pose.lean).toBeGreaterThan(0);
          if (previous) {
            expect(pose.duration).toBeLessThan(previous[i].duration);
            expect(pose.lean).toBeGreaterThan(previous[i].lean);
            expect(pose.lift).toBeGreaterThan(previous[i].lift);
          }
        }
        previous = poses;
      }
      await inspectMotion(page);
    }
    await host.getByRole("button", { name: "C3: Empty" }).click();
    for (const page of [host, guest]) {
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(1);
      expect(await dancingCats(page)).toBe(0);
      await finishMotion(page, 0);
      await expect(page.locator(".board-footnote")).toContainText("MOVE 1");
      await page.clock.fastForward(9999);
      expect(await dancingCats(page)).toBe(0);
      await page.clock.fastForward(1);
      expect(await dancingCats(page)).toBe(3);
      await page.emulateMedia({ reducedMotion: "reduce" });
      await expect.poll(() => dancingCats(page)).toBe(0);
      await page.clock.fastForward(50_000);
      await expect(page.locator(".piece img:visible")).toHaveCount(3);
      await page.clock.fastForward(6000);
      await expect(page.locator(".piece img:visible")).toHaveCount(3);
      await expect(page.locator(".piece .resting:visible")).toHaveCount(0);
    }
    expect(pair.errors).toEqual([]);
  } finally {
    await pair.hostContext.close();
    await pair.guestContext.close();
  }
});

test("after a minute cats knead with alternating paws, curl up and wake on a move", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  const { host, guest } = pair;
  try {
    await seedIdleBoard(pair);
    const savedGame = async () =>
      (await (await host.request.get(`/api/games/${pair.id}`)).json()).game;
    const before = await savedGame();
    for (const page of [host, guest]) {
      await page.clock.fastForward(59_999);
      expect(await dancingCats(page)).toBe(2);
      await page.clock.fastForward(1);
      expect(await dancingCats(page)).toBe(0);
      const resting = page.locator(".piece .resting:visible");
      await expect(resting).toHaveCount(2);
      const strokes = await resting.evaluateAll((cats) =>
        cats.map((cat) => {
          const [left, right] = cat.querySelectorAll(".paw");
          return [0.25, 0.75].map((beat) => {
            for (const paw of [left, right]) {
              const [animation] = paw.getAnimations();
              const { duration, delay } = animation.effect.getTiming();
              animation.pause();
              animation.currentTime = delay + duration * beat;
            }
            return (
              left.getBoundingClientRect().bottom -
              right.getBoundingClientRect().bottom
            );
          });
        }),
      );
      for (const [left, right] of strokes) {
        expect(left).toBeGreaterThan(3);
        expect(right).toBeLessThan(-3);
      }
      await page.clock.fastForward(6000);
      const asleep = await resting.evaluateAll((cats) =>
        cats.map((cat) => {
          for (const animation of cat.getAnimations({ subtree: true }))
            animation.finish();
          const opacity = (part) =>
            Number(getComputedStyle(cat.querySelector(part)).opacity);
          return (
            cat.querySelector(".sleepy-head").getBBox().width > 0 &&
            opacity(".paw") === 0 &&
            opacity(".curled-tail") > 0 &&
            opacity(".snooze") > 0
          );
        }),
      );
      expect(asleep).toEqual([true, true]);
      await expect(page.getByRole("button", { name: "C3: Empty" })).toBeEnabled(
        { enabled: page === host },
      );
    }
    expect(await savedGame()).toEqual(before);
    await host.getByRole("button", { name: "C3: Empty" }).click();
    for (const page of [host, guest]) {
      await expect(page.locator(".board-footnote")).toContainText("MOVE 1");
      await expect(page.locator(".piece img:visible")).toHaveCount(3);
      await expect(page.locator(".piece .resting:visible")).toHaveCount(0);
    }
    expect(pair.errors).toEqual([]);
  } finally {
    await pair.hostContext.close();
    await pair.guestContext.close();
  }
});

test("saved replay repeats locally on either phone with blocked nudges and an off-board cat", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, (state) => {
    state.pieces[0].kind = "cat";
    state.pieces[1].kind = "cat";
    state.pieces[1].pos = { x: 3, y: 2 };
    state.pieces[8].kind = "cat";
    state.pieces[8].pos = { x: 0, y: 2 };
    state.pieces[9].pos = { x: 2, y: 2 };
  });
  await expect(
    pair.host.getByRole("button", { name: "Replay last move", exact: true }),
  ).toHaveCount(0);
  await pair.host.getByRole("button", { name: /Cat 1 in your pool/ }).click();
  await pair.host
    .getByRole("button", { name: "B3: Empty", exact: true })
    .click();
  const saved = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  let mutations = 0;
  for (const page of [pair.host, pair.guest]) {
    await page.emulateMedia({ reducedMotion: "no-preference" });
    // Start the new document with its final preference; WebKit can otherwise
    // deliver the media change after replay starts and correctly cancel it.
    await page.reload();
    await inspectMotion(page);
    page.on("request", (request) => {
      if (request.method() === "POST") mutations++;
    });
    for (let count = 0; count < 2; count++) {
      await page.evaluate(() => {
        window.motionLog = [];
      });
      const button = page.getByRole("button", {
        name: "Replay last move",
        exact: true,
      });
      if (count === 0) {
        await button.focus();
        await button.press("Enter");
      } else await button.click();
      await expect(
        page.getByRole("heading", { name: "Replaying move 1", exact: true }),
      ).toBeVisible();
      await expect(
        page.getByRole("button", { name: "Return to live", exact: true }),
      ).toBeEnabled();
      await expect(
        page.getByRole("button", { name: "Return to live", exact: true }),
      ).toBeFocused();
      await expect(page.locator(".square.available")).toHaveCount(0);
      await expect(page.locator('.piece[data-piece="8"]')).toHaveCount(1);
      await expect(
        page.getByRole("button", { name: /C3:.*kitten/ }),
      ).toBeDisabled();
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(1);
      await finishMotion(page, 0);
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(2);
      expect(
        await page.evaluate(() =>
          Number(window.motionLog[1].node.dataset.piece),
        ),
      ).toBe(8);
      await finishMotion(page, 1);
      await expect(
        page.getByRole("button", { name: "Return to live", exact: true }),
      ).toHaveCount(0);
      await expect(
        page.getByRole("button", { name: "Replay last move", exact: true }),
      ).toBeFocused();
      await expect(page.locator('.piece[data-piece="8"]')).toHaveCount(0);
      expect(
        (await (await page.request.get(`/api/games/${pair.id}`)).json()).game,
      ).toEqual(saved.game);
    }
  }
  expect(mutations).toBe(0);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("saved replay has reduced-motion steps and restores pending opponent graduation", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, (state) => {
    state.pieces[0].kind = "cat";
    for (let id = 8; id < 11; id++) state.pieces[id].pos = { x: id - 8, y: 2 };
    state.pieces[8].kind = "cat";
    state.pieces[11].kind = "cat";
    state.pieces[11].pos = { x: 3, y: 3 };
  });
  await pair.host.getByRole("button", { name: /Cat 1 in your pool/ }).click();
  await pair.host
    .getByRole("button", { name: "D5: Empty", exact: true })
    .click();
  await expect(pair.guest.locator(".option")).toHaveCount(2);
  await pair.guest
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await expect(pair.guest.locator(".option")).toHaveCount(0);
  await expect(pair.guest.locator("#replay-status")).toContainText(
    "Before the move",
  );
  await expect(
    pair.host.getByRole("heading", { name: "Bean is choosing a graduation…" }),
  ).toBeVisible();
  await pair.guest
    .getByRole("button", { name: "Next step", exact: true })
    .click();
  await expect(pair.guest.locator("#replay-status")).toContainText("Placement");
  await pair.guest
    .getByRole("button", { name: "Next step", exact: true })
    .click();
  await expect(pair.guest.locator("#replay-status")).toContainText("Nudges");
  await pair.guest
    .getByRole("button", { name: "Return to live", exact: true })
    .click();
  await expect(pair.guest.locator(".option")).toHaveCount(2);
  await pair.guest.locator('[data-option="1"]').click();
  await pair.guest.getByRole("button", { name: "Confirm selection" }).click();
  await pair.guest.reload();
  await pair.guest.setViewportSize({ width: 320, height: 780 });
  await pair.guest
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  for (let i = 0; i < 3; i++)
    await pair.guest
      .getByRole("button", { name: "Next step", exact: true })
      .click();
  await expect(pair.guest.locator("#replay-status")).toContainText(
    "Graduation",
  );
  await expect(pair.guest.locator(".owner-1.player-card")).toContainText(
    "3 cats in pool",
  );
  expect(
    await pair.guest
      .locator(".piece")
      .evaluateAll(
        (nodes) => nodes.flatMap((node) => node.getAnimations()).length,
      ),
  ).toBe(0);
  expect(
    await pair.guest.evaluate(() => document.documentElement.scrollWidth),
  ).toBeLessThanOrEqual(320);
  expect(
    (await new AxeBuilder({ page: pair.guest }).analyze()).violations,
  ).toEqual([]);
  await pair.guest.screenshot({
    path: `test-results/${testInfo.project.name}-latest-move-replay.png`,
    fullPage: true,
  });
  await pair.guest
    .getByRole("button", { name: "Return to live", exact: true })
    .click();
  await pair.guest
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  await expect(pair.host.locator(".board-footnote")).toContainText("MOVE 2");
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("a new live move cancels saved replay and immediately replaces its recording", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, () => {});
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  await expect(pair.guest.locator(".board-footnote")).toContainText("MOVE 1");
  await expect(
    pair.host.getByRole("button", { name: "Replay last move", exact: true }),
  ).toBeEnabled();
  await pair.host.emulateMedia({ reducedMotion: "no-preference" });
  await inspectMotion(pair.host);
  await pair.host
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await expect
    .poll(() => pair.host.evaluate(() => window.motionLog.length))
    .toBe(1);
  await pair.guest
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  await expect(
    pair.host.getByRole("heading", { name: "Replaying move 1", exact: true }),
  ).toHaveCount(0);
  await expect
    .poll(() => pair.host.evaluate(() => window.motionLog.length))
    .toBe(2);
  await finishMotion(pair.host, 1);
  await expect(pair.host.locator(".board-footnote")).toContainText("MOVE 2");
  await expect(
    pair.host.getByRole("heading", { name: /Your turn/ }),
  ).toBeVisible();
  const after = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(after.game.state.move_count).toBe(2);
  expect(after.game.last_move.before.move_count).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("saved replay cancels safely on return, resize, preferences, hiding, navigation and failure", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, () => {});
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  const saved = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  await expect(
    pair.host.getByRole("button", { name: "Replay last move", exact: true }),
  ).toBeEnabled();
  await pair.host.emulateMedia({ reducedMotion: "no-preference" });
  await inspectMotion(pair.host);
  const cancellations = [
    () =>
      pair.host
        .getByRole("button", { name: "Return to live", exact: true })
        .click(),
    () => pair.host.setViewportSize({ width: 320, height: 780 }),
    () => pair.host.emulateMedia({ reducedMotion: "reduce" }),
    () =>
      pair.host.evaluate(() => {
        Object.defineProperty(document, "hidden", {
          configurable: true,
          value: true,
        });
        document.dispatchEvent(new Event("visibilitychange"));
      }),
  ];
  for (const cancel of cancellations) {
    await pair.host.emulateMedia({ reducedMotion: "no-preference" });
    await pair.host.evaluate(() => {
      window.motionLog = [];
    });
    await pair.host
      .getByRole("button", { name: "Replay last move", exact: true })
      .click();
    await expect
      .poll(() => pair.host.evaluate(() => window.motionLog.length))
      .toBe(1);
    await cancel();
    await expect(
      pair.host.getByRole("button", { name: "Return to live", exact: true }),
    ).toHaveCount(0);
    expect(
      (await (await pair.host.request.get(`/api/games/${pair.id}`)).json())
        .game,
    ).toEqual(saved.game);
  }
  await pair.host.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      value: false,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(pair.host.locator("#connection")).toContainText("Connected");
  await pair.host.emulateMedia({ reducedMotion: "reduce" });
  await pair.hostContext.setOffline(true);
  await expect(pair.host.locator("#connection")).toContainText("Offline");
  await pair.host
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await expect(
    pair.host.getByRole("heading", { name: "Replaying move 1", exact: true }),
  ).toBeVisible();
  await pair.hostContext.setOffline(false);
  await expect(pair.host.locator("#connection")).toContainText("Connected");
  await expect(
    pair.host.getByRole("heading", { name: "Replaying move 1", exact: true }),
  ).toBeVisible();
  await pair.host
    .getByRole("button", { name: "Return to live", exact: true })
    .click();
  await pair.host.emulateMedia({ reducedMotion: "no-preference" });
  await pair.host
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await pair.host.getByRole("link", { name: /Your games/ }).click();
  await pair.host.goto(`/game/${pair.id}`);
  await expect(
    pair.host.getByRole("button", { name: "Replay last move", exact: true }),
  ).toBeVisible();
  const stats = await (await pair.host.request.get("/api/me")).json();
  await pair.host.evaluate(() => {
    const original = Element.prototype.animate;
    let fail = true;
    Element.prototype.animate = function (...args) {
      if (fail && this.matches(".piece")) {
        fail = false;
        throw new Error("Simulated playback failure");
      }
      return original.apply(this, args);
    };
  });
  await pair.host
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await expect(pair.host.locator("#notice")).toContainText(
    "Could not finish the replay",
  );
  await expect(
    pair.host.getByRole("button", { name: "Return to live", exact: true }),
  ).toHaveCount(0);
  expect(
    (await (await pair.host.request.get(`/api/games/${pair.id}`)).json()).game,
  ).toEqual(saved.game);
  expect((await (await pair.host.request.get("/api/me")).json()).stats).toEqual(
    stats.stats,
  );
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("a saved winning replay opens the final quilt without replaying the celebration", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, (state) => {
    for (let id = 0; id < 2; id++) {
      state.pieces[id].kind = "cat";
      state.pieces[id].pos = { x: id + 1, y: 2 };
    }
    state.pieces[2].kind = "cat";
  });
  await pair.host.getByRole("button", { name: /Cat 1 in your pool/ }).click();
  await pair.host
    .getByRole("button", { name: "D3: Empty", exact: true })
    .click();
  await expect(pair.host.locator(".cat-party")).toBeVisible();
  const saved = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  await pair.host
    .getByRole("button", { name: "Replay last move", exact: true })
    .click();
  await expect(pair.host.locator(".cat-party")).toHaveCount(0);
  await pair.host
    .getByRole("button", { name: "Next step", exact: true })
    .click();
  await pair.host
    .getByRole("button", { name: "Return to live", exact: true })
    .click();
  await expect(
    pair.host.getByRole("heading", { name: "The final quilt", exact: true }),
  ).toBeVisible();
  await expect(pair.host.locator(".piece.cat")).toHaveCount(3);
  await expect(pair.host.locator(".cat-party")).toHaveCount(0);
  expect(
    (await (await pair.host.request.get(`/api/games/${pair.id}`)).json()).game,
  ).toEqual(saved.game);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("nudged opponent graduation animates into their pool on both phones", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await seedBoard(pair, (state) => {
    state.pieces[0].kind = "cat";
    for (const [id, kind, x, y] of [
      [8, "cat", 1, 2],
      [9, "kitten", 2, 2],
      [10, "cat", 3, 3],
    ]) {
      state.pieces[id].kind = kind;
      state.pieces[id].pos = { x, y };
    }
  });
  for (const page of [pair.host, pair.guest]) await inspectMotion(page);
  await pair.host.getByRole("button", { name: /Cat 1 in your pool/ }).click();
  await pair.host
    .getByRole("button", { name: "D5: Empty", exact: true })
    .click();
  for (const page of [pair.host, pair.guest]) {
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(1);
    await finishMotion(page, 0);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(2);
    await finishMotion(page, 1);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(5);
    const graduates = await page.evaluate(() =>
      window.motionLog.slice(2).map(({ node }) => ({
        id: Number(node.dataset.piece),
        cat: node.classList.contains("cat"),
      })),
    );
    expect(graduates).toEqual([8, 9, 10].map((id) => ({ id, cat: true })));
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(2)) animation.finish();
    });
    await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
    await expect(page.locator(".piece")).toHaveCount(1);
    await expect(page.locator(".owner-1.player-card")).toContainText(
      "3 cats in pool",
    );
    await page.evaluate(() => {
      window.motionLog = [];
    });
    await page
      .getByRole("button", { name: "Replay last move", exact: true })
      .click();
    await expect(page.locator('.piece[data-piece="9"]')).toHaveClass(/kitten/);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(1);
    await finishMotion(page, 0);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(2);
    await finishMotion(page, 1);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(5);
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(2)) animation.finish();
    });
    await expect(
      page.getByRole("button", { name: "Return to live", exact: true }),
    ).toHaveCount(0);
    await expect(page.locator(".piece")).toHaveCount(1);
  }
  const host = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  const guest = await (
    await pair.guest.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(host.game).toEqual(guest.game);
  expect(host.game.state.turn).toBe(1);
  expect(host.game.state.move_count).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("both owners choose graduations before the opponent places, including after refresh", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  await seedBoard(pair, (state) => {
    for (let id = 0; id < 4; id++) state.pieces[id].pos = { x: id, y: 0 };
    state.pieces[4].kind = "cat";
    for (let id = 8; id < 11; id++) state.pieces[id].pos = { x: id - 8, y: 2 };
    state.pieces[8].kind = "cat";
    state.pieces[11].kind = "cat";
    state.pieces[11].pos = { x: 3, y: 3 };
  });
  await pair.host.getByRole("button", { name: /Cat 1 in your pool/ }).click();
  await pair.host
    .getByRole("button", { name: "D5: Empty", exact: true })
    .click();
  await expect(pair.host.locator(".option")).toHaveCount(2);
  await expect(pair.guest.locator(".graduation")).toHaveCount(0);
  await pair.host.locator('[data-option="1"]').click();
  await pair.host.getByRole("button", { name: "Confirm selection" }).click();
  await expect(
    pair.guest.getByRole("heading", { name: "Choose pieces to graduate" }),
  ).toBeVisible();
  await expect(
    pair.host.getByRole("heading", { name: "Bean is choosing a graduation…" }),
  ).toBeVisible();
  await expect(pair.host.locator(".graduation")).toHaveCount(0);
  // The placing player had selected option 1; the new owner's choice starts at 0.
  await expect(
    pair.host.locator('.square.chosen[data-x="0"][data-y="2"]'),
  ).toHaveCount(1);
  for (const page of [pair.host, pair.guest]) {
    await page.reload();
    await expect(page.locator(".player-card.active")).toHaveClass(/owner-1/);
    await expect(page.locator(".square.available")).toHaveCount(0);
    await expect(page.locator(".piece-picker")).toHaveCount(0);
    await expect(page.locator(".owner-0.player-card")).toContainText(
      "3 cats in pool",
    );
  }
  await expect(pair.host.locator(".graduation")).toHaveCount(0);
  await expect(pair.guest.locator(".option")).toHaveCount(2);
  await pair.guest.locator('[data-option="1"]').click();
  await pair.guest.getByRole("button", { name: "Confirm selection" }).click();
  await expect(
    pair.guest.getByRole("heading", { name: /Your turn/ }),
  ).toBeVisible();
  await expect(pair.guest.locator(".owner-1.player-card")).toContainText(
    "3 cats in pool",
  );
  await expect(pair.host.locator(".square.available")).toHaveCount(0);
  for (const page of [pair.host, pair.guest]) {
    await page
      .getByRole("button", { name: "Replay last move", exact: true })
      .click();
    for (const label of ["Placement", "Nudges", "Graduation", "Graduation"]) {
      await page
        .getByRole("button", { name: "Next step", exact: true })
        .click();
      await expect(page.locator("#replay-status")).toContainText(label);
    }
    for (const owner of [0, 1])
      await expect(page.locator(`.owner-${owner}.player-card`)).toContainText(
        "3 cats in pool",
      );
    await page
      .getByRole("button", { name: "Return to live", exact: true })
      .click();
  }
  await pair.guest
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  for (const page of [pair.host, pair.guest])
    await expect(page.locator(".board-footnote")).toContainText("MOVE 2");
  const host = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  const guest = await (
    await pair.guest.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(host.game).toEqual(guest.game);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("cats and kittens tumble visibly over every edge in the push direction", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  const edges = [
    { x: 0, y: 2, dx: -1, dy: 0 },
    { x: 5, y: 2, dx: 1, dy: 0 },
    { x: 2, y: 0, dx: 0, dy: -1 },
    { x: 2, y: 5, dx: 0, dy: 1 },
    { x: 0, y: 0, dx: -1, dy: -1 },
    { x: 5, y: 0, dx: 1, dy: -1 },
    { x: 0, y: 5, dx: -1, dy: 1 },
    { x: 5, y: 5, dx: 1, dy: 1 },
  ];
  for (const [index, edge] of edges.entries()) {
    await seedBoard(pair, (state) => {
      state.pieces[0].kind = index % 2 ? "cat" : "kitten";
      state.pieces[8].kind = index % 2 ? "cat" : "kitten";
      state.pieces[8].pos = { x: edge.x, y: edge.y };
    });
    for (const page of [pair.host, pair.guest]) await inspectMotion(page);
    if (index % 2)
      await pair.host
        .getByRole("button", { name: /Cat 1 in your pool/ })
        .click();
    await pair.host
      .locator(`[data-x="${edge.x - edge.dx}"][data-y="${edge.y - edge.dy}"]`)
      .click();
    for (const page of [pair.host, pair.guest]) {
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(1);
      const cell = await page
        .locator(`[data-x="${edge.x}"][data-y="${edge.y}"]`)
        .boundingBox();
      await finishMotion(page, 0);
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(2);
      await page.evaluate(() => {
        window.motionLog[1].animation.currentTime = 750 * 0.7;
      });
      const frame = await page.evaluate(() => {
        const node = window.motionLog[1].node;
        const rect = node.getBoundingClientRect();
        return {
          x: rect.x + rect.width / 2,
          y: rect.y + rect.height / 2,
          opacity: getComputedStyle(node).opacity,
          connected: node.isConnected,
          transform: getComputedStyle(node).transform,
          width: document.documentElement.scrollWidth,
        };
      });
      expect(frame.connected).toBe(true);
      expect(Number(frame.opacity)).toBe(1);
      if (edge.dx)
        expect((frame.x - cell.x - cell.width / 2) * edge.dx).toBeGreaterThan(
          cell.width / 2,
        );
      if (edge.dy)
        expect((frame.y - cell.y - cell.height / 2) * edge.dy).toBeGreaterThan(
          cell.height / 2,
        );
      expect(frame.transform).not.toMatch(/^matrix\(1, 0, 0, 1,/);
      expect(frame.width).toBeLessThanOrEqual(390);
      if (index === 5 && page === pair.host)
        await page.screenshot({
          path: `test-results/${testInfo.project.name}-diagonal-tumble.png`,
        });
      await finishMotion(page, 1);
      await expect(page.locator('.piece[data-piece="8"]')).toHaveCount(0);
      await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
    }
    const saved = await (
      await pair.host.request.get(`/api/games/${pair.id}`)
    ).json();
    expect(saved.game.state.pieces[8].pos).toBeNull();
  }
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("automatic graduation follows placement and visibly returns adult cats to the pool", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  await seedBoard(pair, (state) => {
    state.pieces[0].kind = "cat";
    for (let id = 0; id < 3; id++) state.pieces[id].pos = { x: id, y: 0 };
  });
  for (const page of [pair.host, pair.guest]) await inspectMotion(page);
  await pair.host
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  for (const page of [pair.host, pair.guest]) {
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(1);
    await finishMotion(page, 0);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(4);
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(1))
        animation.currentTime = 600 * 0.45;
    });
    for (let id = 0; id < 3; id++) {
      const node = page.locator(`.piece[data-piece="${id}"]`);
      await expect(node).toHaveClass(/cat/);
      await expect(node.locator("img")).toHaveAttribute("src", "/adult.svg");
      const r = await node.boundingBox();
      const cell = await page
        .locator(`[data-x="${id}"][data-y="0"]`)
        .boundingBox();
      expect(r.y).toBeLessThan(cell.y - 5);
      expect(r.height).toBeGreaterThan(cell.height);
    }
    if (page === pair.host)
      await page.screenshot({
        path: `test-results/${testInfo.project.name}-graduation-bounce.png`,
      });
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(1)) animation.finish();
    });
    await expect(page.locator(".piece")).toHaveCount(1);
    await expect(page.locator(".owner-0.player-card")).toContainText(
      "3 cats in pool",
    );
    await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
  }
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("navigation cancels motion and returning shows the saved position without replay", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await seedBoard(pair, () => {});
  await inspectMotion(pair.host);
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  await expect
    .poll(() => pair.host.evaluate(() => window.motionLog.length))
    .toBe(1);
  await pair.host.getByRole("link", { name: "Your games" }).click();
  await expect(
    pair.host.getByRole("button", { name: "Start a game" }),
  ).toBeVisible();
  expect(
    await pair.host.evaluate(() => window.motionLog[0].animation.playState),
  ).toBe("idle");
  await pair.host.locator(`a[href="/game/${pair.id}"]`).click();
  await expect(
    pair.host.getByRole("button", { name: /C3:.*kitten/ }),
  ).toBeVisible();
  await expect(pair.host.locator("#app")).toHaveAttribute("aria-busy", "false");
  expect(await pair.host.evaluate(() => window.motionLog.length)).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("reduced motion can cancel a bounce and future turns appear immediately", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await seedBoard(pair, () => {});
  await inspectMotion(pair.host);
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  await expect
    .poll(() => pair.host.evaluate(() => window.motionLog.length))
    .toBe(1);
  await pair.host.emulateMedia({ reducedMotion: "reduce" });
  await expect(pair.host.locator("#app")).toHaveAttribute("aria-busy", "false");
  expect(
    await pair.host.evaluate(() => window.motionLog[0].animation.playState),
  ).toBe("idle");
  await pair.guest
    .getByRole("button", { name: "D3: Empty", exact: true })
    .click();
  await expect(
    pair.host.getByRole("button", { name: /B3:.*kitten/ }),
  ).toBeVisible();
  expect(await pair.host.evaluate(() => window.motionLog.length)).toBe(1);
  await expect(pair.host.locator('[data-x="5"][data-y="5"]')).toBeEnabled();
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("multiple neighbors hop together after landing", async ({ browser }) => {
  const pair = await createPair(browser);
  await seedBoard(pair, (state) => {
    state.pieces[8].pos = { x: 1, y: 2 };
    state.pieces[9].pos = { x: 3, y: 2 };
  });
  for (const page of [pair.host, pair.guest]) await inspectMotion(page);
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  for (const page of [pair.host, pair.guest]) {
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(1);
    await finishMotion(page, 0);
    await expect
      .poll(() => page.evaluate(() => window.motionLog.length))
      .toBe(3);
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(1))
        animation.currentTime = 750 * 0.4;
    });
    for (const [id, x, dx] of [
      [8, 1, -1],
      [9, 3, 1],
    ]) {
      const cell = await page
        .locator(`[data-x="${x}"][data-y="2"]`)
        .boundingBox();
      const r = await page.locator(`.piece[data-piece="${id}"]`).boundingBox();
      expect((r.x - cell.x) * dx).toBeGreaterThan(5);
      expect(r.y).toBeLessThan(cell.y - 5);
    }
    await page.evaluate(() => {
      for (const { animation } of window.motionLog.slice(1)) animation.finish();
    });
    await expect(page.locator("#app")).toHaveAttribute("aria-busy", "false");
    await expect(
      page.getByRole("button", { name: /A3:.*kitten/ }),
    ).toBeVisible();
    await expect(
      page.getByRole("button", { name: /E3:.*kitten/ }),
    ).toBeVisible();
  }
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("hiding the page cancels motion and resumes from the saved board", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await seedBoard(pair, () => {});
  await inspectMotion(pair.host);
  await pair.host
    .getByRole("button", { name: "C3: Empty", exact: true })
    .click();
  await expect
    .poll(() => pair.host.evaluate(() => window.motionLog.length))
    .toBe(1);
  // Headless contexts do not hide tabs; deliver the same visibility state/event
  // as a phone sleeping, while exercising the real cancellation/reconnect code.
  await pair.host.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      value: true,
      configurable: true,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(pair.host.locator("#connection")).toContainText("Paused");
  expect(
    await pair.host.evaluate(() => window.motionLog[0].animation.playState),
  ).toBe("idle");
  await expect(
    pair.host.getByRole("button", { name: /C3:.*kitten/ }),
  ).toBeVisible();
  await pair.host.evaluate(() => {
    delete document.hidden;
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(pair.host.locator("#connection")).toContainText("Connected");
  await expect(pair.host.locator("#app")).toHaveAttribute("aria-busy", "false");
  expect(await pair.host.evaluate(() => window.motionLog.length)).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

const sevenPositions = [
  [0, 0],
  [2, 0],
  [4, 0],
  [1, 2],
  [3, 2],
  [5, 2],
  [0, 4],
];

async function fullQuiltChoice(pair, mixed = false) {
  await seedBoard(pair, (state) => {
    sevenPositions.forEach(([x, y], id) => {
      state.pieces[id].pos = { x, y };
    });
    if (mixed) state.pieces[0].kind = "cat";
    state.pieces[8].pos = { x: 5, y: 0 };
  });
  await pair.host
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  await expect(pair.host.locator("#app")).toHaveAttribute("aria-busy", "false");
  await expect(pair.host.locator(".square.upgradeable:enabled")).toHaveCount(8);
}

test("the eighth kitten lets you tap a piece directly after refresh", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  await fullQuiltChoice(pair);
  await expect(pair.host.locator(".game-status")).toContainText(
    "Your quilt is full. Tap a kitten to upgrade it.",
  );
  await expect(pair.host.locator(".option")).toHaveCount(0);
  await expect(pair.host.locator("#graduate")).toHaveCount(0);
  await expect(pair.host.locator(".square.chosen")).toHaveCount(0);
  await expect(pair.host.locator('[data-x="5"][data-y="0"]')).toBeDisabled();
  await expect(pair.host.locator('[data-x="5"][data-y="3"]')).toBeDisabled();
  await expect(pair.guest.locator(".square:enabled")).toHaveCount(0);
  await pair.host.reload();
  await expect(pair.host.locator(".square.upgradeable:enabled")).toHaveCount(8);
  await pair.hostContext.setOffline(true);
  await expect(pair.host.locator("#connection")).toContainText("Offline");
  await expect(pair.host.locator(".square:enabled")).toHaveCount(0);
  await pair.hostContext.setOffline(false);
  await expect(pair.host.locator("#connection")).toContainText("Connected");
  await expect(pair.host.locator(".square.upgradeable:enabled")).toHaveCount(8);
  expect(
    (await new AxeBuilder({ page: pair.host }).analyze()).violations,
  ).toEqual([]);
  await pair.host.screenshot({
    path: `test-results/${testInfo.project.name}-tap-upgrade.png`,
  });
  const before = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  let submissions = 0;
  pair.host.on("request", (request) => {
    if (
      request.url().endsWith(`/api/games/${pair.id}/actions`) &&
      request.method() === "POST"
    )
      submissions++;
  });
  // Two rapid activation attempts must commit only one graduation.
  await pair.host.locator('[data-x="2"][data-y="0"]').evaluate((node) => {
    node.addEventListener("click", () => node.click(), { once: true });
  });
  await pair.host.locator('[data-x="2"][data-y="0"]').tap();
  await expect(pair.host.locator("#app")).toHaveAttribute("aria-busy", "false");
  await expect(pair.host.locator(".square.upgradeable")).toHaveCount(0);
  await expect(pair.guest.locator(".owner-0.player-card")).toContainText(
    "1 cat in pool",
  );
  const after = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(after.game.state.pieces[1].kind).toBe("cat");
  expect(after.game.state.pieces[1].pos).toBeNull();
  expect(after.game.revision).toBe(before.game.revision + 1);
  expect(after.game.state.turn).toBe(1);
  expect(submissions).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("mixed full quilts allow an adult return with keyboard activation", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await fullQuiltChoice(pair, true);
  await expect(pair.host.locator(".game-status")).toContainText(
    "Kittens become cats; cats return to your pool.",
  );
  const target = pair.host.locator('[data-x="0"][data-y="0"]');
  await expect(target).toHaveAccessibleName(/Return cat/);
  await target.focus();
  await pair.host.keyboard.press("Enter");
  await expect(pair.guest.locator(".owner-0.player-card")).toContainText(
    "1 cat in pool",
  );
  const after = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(after.game.state.pieces[0].kind).toBe("cat");
  expect(after.game.state.pieces[0].pos).toBeNull();
  expect(
    after.game.state.pieces.filter((p) => p.owner === 0 && p.pos),
  ).toHaveLength(7);
  expect(after.game.state.turn).toBe(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("full quilts resolve triples before offering single piece retrieval", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await seedBoard(pair, (state) => {
    // Pre-existing triple is resolved by the actual eighth placement.
    const positions = [
      [0, 0],
      [1, 0],
      [2, 0],
      [4, 0],
      [1, 2],
      [3, 2],
      [5, 2],
    ];
    positions.forEach(([x, y], id) => {
      state.pieces[id].pos = { x, y };
    });
  });
  await pair.host
    .getByRole("button", { name: "F6: Empty", exact: true })
    .click();
  await expect(pair.host.locator(".square.upgradeable:enabled")).toHaveCount(0);
  await expect(pair.host.locator(".option")).toHaveCount(0);
  await expect(pair.guest.locator(".owner-0.player-card")).toContainText(
    "3 cats in pool",
  );
  const after = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(
    after.game.state.pieces.filter(
      (p) => p.owner === 0 && p.kind === "cat" && !p.pos,
    ),
  ).toHaveLength(3);
  expect(after.game.state.turn).toBe(1);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

async function resignGuest(pair) {
  await pair.guest.getByRole("button", { name: "Resign this game" }).click();
  await pair.guest.getByRole("button", { name: "Resign", exact: true }).click();
  await expect(
    pair.host.getByRole("heading", { name: "You won the quilt!", exact: true }),
  ).toBeVisible();
  await expect(
    pair.guest.getByRole("heading", {
      name: "Roo wins the quilt!",
      exact: true,
    }),
  ).toBeVisible();
}

test("both phones celebrate the winner with dancing cats and can inspect the final quilt", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  await resignGuest(pair);
  for (const page of [pair.host, pair.guest]) {
    await expect(page.locator(".cat-party")).toHaveAttribute(
      "data-winner",
      "0",
    );
    await expect(page.locator(".cat-party .cat.owner-0")).toHaveCount(3);
    await expect(page.locator(".cat-party .cat.owner-1")).toHaveCount(0);
    await expect(page.locator(".champion .cat")).toHaveAttribute(
      "src",
      "/adult.svg",
    );
    await expect(page.locator(".kitten-dancer .cat")).toHaveCount(2);
    await expect(page.locator(".result-reason")).toHaveText(
      "Won by resignation",
    );
    await expect(page.locator(".board")).toHaveCount(0);
    await page.evaluate(() => {
      window.savedParty = document.querySelector(".cat-party");
      const actor = document.querySelector(".champion");
      window.dance = actor.getAnimations()[0];
      window.dance.pause();
      window.dance.currentTime = 300;
    });
    const motion = await page
      .locator(".champion")
      .evaluate((node) => getComputedStyle(node).transform);
    expect(motion).not.toBe("none");
    expect(motion).not.toBe("matrix(1, 0, 0, 1, 0, 0)");
    const timing = await page.evaluate(() =>
      window.dance.effect.getComputedTiming(),
    );
    expect(timing.activeDuration).toBe(4800);
    await page.evaluate(() => window.dance.finish());
    expect(
      await page
        .locator(".champion")
        .evaluate((node) => getComputedStyle(node).transform),
    ).toMatch(/^(none|matrix\(1, 0, 0, 1, 0, 0\))$/);
    await expect(page.locator(".result-card")).toHaveCSS("opacity", "1");
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    await page.screenshot({
      path: `test-results/${testInfo.project.name}-${page === pair.host ? "winner" : "loser"}.png`,
    });
  }
  // Reconnect carries the same revision; it must preserve the finished dance.
  await pair.hostContext.setOffline(true);
  await pair.hostContext.setOffline(false);
  // Await a real SSE snapshot after the online handler reconnects. Observing
  // the native stream avoids asserting identity before the reply arrives.
  await pair.host.evaluate(
    () =>
      new Promise((resolve) => {
        const NativeEventSource = window.EventSource;
        window.EventSource = class extends NativeEventSource {
          constructor(url) {
            super(url);
            this.addEventListener(
              "snapshot",
              () => {
                window.EventSource = NativeEventSource;
                setTimeout(resolve, 0);
              },
              { once: true },
            );
          }
        };
        window.dispatchEvent(new Event("online"));
      }),
  );
  await expect
    .poll(() =>
      pair.host.evaluate(
        () => window.savedParty === document.querySelector(".cat-party"),
      ),
    )
    .toBe(true);
  await pair.host
    .getByRole("button", { name: "View final quilt", exact: true })
    .click();
  await expect(pair.host.locator(".square")).toHaveCount(36);
  await expect(pair.host.locator(".square:enabled")).toHaveCount(0);
  await pair.host
    .getByRole("button", { name: "Back to celebration", exact: false })
    .click();
  await expect(pair.host.locator(".champion")).toBeVisible();
  expect(
    await pair.host.evaluate(
      () => window.savedParty === document.querySelector(".cat-party"),
    ),
  ).toBe(false);
  await pair.host.reload();
  await expect(
    pair.host.getByRole("heading", { name: "You won the quilt!", exact: true }),
  ).toBeVisible();
  await pair.host
    .getByRole("link", { name: "Your games", exact: true })
    .click();
  await pair.host.getByRole("tab", { name: "Past games" }).click();
  await pair.host.locator(`a[href="/game/${pair.id}"]`).click();
  await expect(
    pair.host.getByRole("heading", { name: "You won the quilt!", exact: true }),
  ).toBeVisible();
  await pair.host
    .getByRole("link", { name: "Your games", exact: true })
    .click();
  await expect(
    pair.host.getByRole("button", { name: "Start a game", exact: true }),
  ).toBeVisible();
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

for (const win of ["three_cats", "eight_cats"]) {
  test(`${win} waits for the last landing before showing a crowned winner`, async ({
    browser,
  }) => {
    const pair = await createPair(browser);
    await seedBoard(pair, (state) => {
      state.turn = 1;
      for (const p of state.pieces.filter((p) => p.owner === 1)) p.kind = "cat";
      if (win === "three_cats") {
        state.pieces[8].pos = { x: 0, y: 0 };
        state.pieces[9].pos = { x: 1, y: 0 };
        state.pieces[10].pos = { x: 2, y: 0 };
      } else
        sevenPositions.forEach(([x, y], i) => {
          state.pieces[8 + i].pos = { x, y };
        });
    });
    for (const page of [pair.host, pair.guest]) await inspectMotion(page);
    await pair.guest
      .getByRole("button", { name: /Cat .* in your pool/ })
      .click();
    await pair.guest
      .getByRole("button", { name: "F6: Empty", exact: true })
      .click();
    for (const page of [pair.host, pair.guest]) {
      await expect
        .poll(() => page.evaluate(() => window.motionLog.length))
        .toBe(1);
      await expect(page.locator(".cat-party")).toHaveCount(0);
      await expect(page.locator(".board")).toBeVisible();
      await finishMotion(page, 0);
      await expect(page.locator(".cat-party")).toHaveAttribute(
        "data-winner",
        "1",
      );
      await expect(page.locator(".cat-party .cat.owner-1")).toHaveCount(3);
      await expect(page.locator(".result-reason")).toHaveText(
        win === "three_cats"
          ? "Three cats in a row"
          : "Eight cats on the quilt",
      );
    }
    await expect(
      pair.guest.getByRole("heading", {
        name: "You won the quilt!",
        exact: true,
      }),
    ).toBeVisible();
    await expect(
      pair.host.getByRole("heading", {
        name: "Bean wins the quilt!",
        exact: true,
      }),
    ).toBeVisible();
    expect(pair.errors).toEqual([]);
    await pair.hostContext.close();
    await pair.guestContext.close();
  });
}

test("reduced-motion finales are static and long names fit at 320px", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  for (const page of [pair.host, pair.guest]) {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 320, height: 780 });
  }
  // Exercise an actual user name through creation in the existing long-name test;
  // this fixture additionally checks rendering/escaping in the loss heading.
  execFileSync("python3", [
    "-c",
    'import sqlite3,sys; c=sqlite3.connect("target/browser-data/quiltfall.db"); c.execute("UPDATE players SET name=? WHERE id=(SELECT host_id FROM games WHERE id=?)",(sys.argv[2],sys.argv[1])); c.commit()',
    pair.id,
    "W".repeat(32),
  ]);
  await pair.host.reload();
  await pair.guest.reload();
  await pair.guest.getByRole("button", { name: "Resign this game" }).click();
  await pair.guest.getByRole("button", { name: "Resign", exact: true }).click();
  for (const page of [pair.host, pair.guest]) {
    await expect(page.locator(".cat-party")).toBeVisible();
    expect(
      await page
        .locator(".cat-party")
        .evaluate((node) => node.getAnimations({ subtree: true }).length),
    ).toBe(0);
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBeLessThanOrEqual(320);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    await expect(
      page.getByRole("button", { name: "View final quilt", exact: true }),
    ).toBeVisible();
  }
  await pair.hostContext.close();
  await pair.guestContext.close();
});

for (const senderSeat of [0, 1]) {
  test(`seat ${senderSeat} offers a rematch and both phones play another saved quilt`, async ({
    browser,
  }, testInfo) => {
    const pair = await createPair(browser);
    await resignGuest(pair);
    const sender = senderSeat === 0 ? pair.host : pair.guest;
    const recipient = senderSeat === 0 ? pair.guest : pair.host;
    const senderName = senderSeat === 0 ? "Roo" : "Bean";
    const partnerName = senderSeat === 0 ? "Bean" : "Roo";
    for (const page of [sender, recipient]) {
      await page.evaluate(() => {
        window.finale = document.querySelector(".cat-party");
      });
    }
    if (senderSeat === 0) {
      await recipient.getByRole("button", { name: "View final quilt" }).click();
    }
    await sender
      .getByRole("button", {
        name: `Play again with ${partnerName}`,
        exact: true,
      })
      .click();
    await expect(sender.locator(".rematch-controls")).toContainText(
      `Waiting for ${partnerName}…`,
    );
    await expect(recipient.locator(".rematch-controls")).toContainText(
      `${senderName} wants another round`,
    );
    expect(
      await sender.evaluate(
        () => window.finale === document.querySelector(".cat-party"),
      ),
    ).toBe(true);
    if (senderSeat === 1) {
      expect(
        await recipient.evaluate(
          () => window.finale === document.querySelector(".cat-party"),
        ),
      ).toBe(true);
    } else {
      await expect(recipient.locator(".board")).toBeVisible();
      await recipient
        .getByRole("button", { name: "Back to celebration", exact: false })
        .click();
      await expect(recipient.locator(".rematch-controls")).toContainText(
        `${senderName} wants another round`,
      );
    }
    await expect(sender.locator(".result-card")).toHaveCSS("opacity", "1");
    await expect(recipient.locator(".result-card")).toHaveCSS("opacity", "1");
    for (const page of [sender, recipient]) {
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    }
    await recipient.screenshot({
      path: `test-results/${testInfo.project.name}-rematch-offer-${senderSeat}.png`,
    });
    await recipient
      .getByRole("button", { name: "Play again", exact: true })
      .click();
    await expect(pair.host).not.toHaveURL(new RegExp(`${pair.id}$`));
    const nextURL = pair.host.url();
    await expect(pair.guest).toHaveURL(nextURL);
    for (const [seat, page] of [pair.host, pair.guest].entries()) {
      await expect(page.locator("#connection")).toContainText("Connected");
      await expect(page.locator(".board")).toBeVisible();
      await expect(page.locator(".invite-box")).toHaveCount(0);
      const snap = await (
        await page.request.get(
          `${new URL(nextURL).pathname.replace("/game/", "/api/games/")}`,
        )
      ).json();
      expect(snap.you).toBe(seat);
      expect(snap.game.players.map((p) => p.name)).toEqual(["Roo", "Bean"]);
      expect(snap.game.state.move_count).toBe(0);
      expect(
        snap.game.state.pieces.every(
          (p) => p.kind === "kitten" && p.pos === null,
        ),
      ).toBe(true);
      expect(
        (await (await page.request.get("/api/me")).json()).stats.played,
      ).toBe(1);
    }
    await sender.goto(`/game/${pair.id}`);
    await expect(
      sender.getByRole("link", { name: "Open next game", exact: true }),
    ).toBeVisible();
    await expect(sender).toHaveURL(new RegExp(`${pair.id}$`));
    await expect(sender.locator(".result-reason")).toHaveText(
      "Won by resignation",
    );
    await sender
      .getByRole("link", { name: "Open next game", exact: true })
      .click();
    await expect(sender).toHaveURL(nextURL);
    await expect(sender.locator("#connection")).toContainText("Connected");
    // Repeat the complete flow to ensure the new game is independently rematchable.
    await resignGuest(pair);
    await pair.host
      .getByRole("button", { name: "Play again with Bean", exact: true })
      .click();
    await pair.guest
      .getByRole("button", { name: "Play again", exact: true })
      .click();
    await expect(pair.host).not.toHaveURL(nextURL);
    await expect(pair.guest).toHaveURL(pair.host.url());
    await expect(pair.host.locator(".board")).toBeVisible();
    expect(
      (await (await pair.host.request.get("/api/me")).json()).stats.played,
    ).toBe(2);
    expect(pair.errors).toEqual([]);
    await pair.hostContext.close();
    await pair.guestContext.close();
  });
}

test("rematch offers survive refresh and can be declined or cancelled on narrow phones", async ({
  browser,
}) => {
  const hostName = "W".repeat(32);
  const pair = await createPair(browser, { hostName });
  for (const page of [pair.host, pair.guest]) {
    await page.setViewportSize({ width: 320, height: 780 });
    await page.emulateMedia({ reducedMotion: "reduce" });
  }
  await pair.guest.getByRole("button", { name: "Resign this game" }).click();
  await pair.guest.getByRole("button", { name: "Resign", exact: true }).click();
  await pair.host
    .getByRole("button", { name: "Play again with Bean", exact: true })
    .click();
  await pair.guest.reload();
  await expect(pair.guest.locator(".rematch-controls")).toContainText(
    `${hostName} wants another round`,
  );
  for (const page of [pair.host, pair.guest]) {
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth <= 320),
    ).toBe(true);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  }
  await pair.guest
    .getByRole("button", { name: "Not now", exact: true })
    .click();
  await expect(
    pair.host.getByRole("button", {
      name: "Play again with Bean",
      exact: true,
    }),
  ).toBeEnabled();
  await pair.guest
    .getByRole("button", { name: `Play again with ${hostName}`, exact: true })
    .click();
  await expect(
    pair.host.getByRole("button", { name: "Play again", exact: true }),
  ).toBeEnabled();
  await pair.guest
    .getByRole("button", { name: "Cancel offer", exact: true })
    .click();
  await expect(
    pair.host.getByRole("button", {
      name: "Play again with Bean",
      exact: true,
    }),
  ).toBeEnabled();
  await pair.host.evaluate(() => window.dispatchEvent(new Event("offline")));
  await expect(
    pair.host.getByRole("button", {
      name: "Play again with Bean",
      exact: true,
    }),
  ).toBeDisabled();
  await pair.host.evaluate(() => window.dispatchEvent(new Event("online")));
  await expect(
    pair.host.getByRole("button", {
      name: "Play again with Bean",
      exact: true,
    }),
  ).toBeEnabled();
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("reconnecting a phone follows acceptance without replaying or creating another game", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await resignGuest(pair);
  await pair.host
    .getByRole("button", { name: "Play again with Bean", exact: true })
    .click();
  await expect(
    pair.guest.getByRole("button", { name: "Play again", exact: true }),
  ).toBeEnabled();
  // Closing the real stream through the existing visibility handler models a sleeping phone.
  await pair.host.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      value: true,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await pair.guest
    .getByRole("button", { name: "Play again", exact: true })
    .click();
  await expect(pair.guest).not.toHaveURL(new RegExp(`${pair.id}$`));
  await expect(pair.host).toHaveURL(new RegExp(`${pair.id}$`));
  await pair.host.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      value: false,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(pair.host).toHaveURL(pair.guest.url());
  await expect(pair.host.locator(".board")).toBeVisible();
  const profile = await (await pair.host.request.get("/api/me")).json();
  expect(profile.active).toHaveLength(1);
  expect(profile.history).toHaveLength(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("a lost acceptance response recovers the saved next quilt", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await resignGuest(pair);
  await pair.host
    .getByRole("button", { name: "Play again with Bean", exact: true })
    .click();
  await expect(
    pair.guest.getByRole("button", { name: "Play again", exact: true }),
  ).toBeEnabled();
  await pair.guest.route(`**/api/games/${pair.id}/rematch`, async (route) => {
    // Stop SSE before the real commit so recovery must read the saved snapshot.
    await pair.guest.evaluate(() => {
      Object.defineProperty(document, "hidden", {
        configurable: true,
        value: true,
      });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    const response = await route.fetch();
    expect(response.status()).toBe(200);
    await route.abort("failed");
  });
  await pair.guest
    .getByRole("button", { name: "Play again", exact: true })
    .click();
  await expect(pair.guest).not.toHaveURL(new RegExp(`${pair.id}$`));
  await expect(pair.host).toHaveURL(pair.guest.url());
  await pair.guest.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      value: false,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(pair.guest.locator("#connection")).toContainText("Connected");
  await expect(pair.guest.locator(".board")).toBeVisible();
  expect(
    (await (await pair.host.request.get("/api/me")).json()).active,
  ).toHaveLength(1);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("a delayed rematch response cannot replace a newly opened game", async ({
  browser,
}) => {
  const pair = await createPair(browser);
  await resignGuest(pair);
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  let arrived;
  const received = new Promise((resolve) => {
    arrived = resolve;
  });
  await pair.host.route(`**/api/games/${pair.id}/rematch`, async (route) => {
    const response = await route.fetch();
    arrived();
    await held;
    await route.fulfill({ response });
  });
  await pair.host
    .getByRole("button", { name: "Play again with Bean", exact: true })
    .click();
  await received;
  await expect(
    pair.host.getByRole("button", { name: "Cancel offer", exact: true }),
  ).toBeDisabled();
  await pair.host
    .getByRole("link", { name: "Your games", exact: true })
    .click();
  await pair.host
    .getByRole("button", { name: "Start a game", exact: true })
    .click();
  await expect(
    pair.host.getByRole("heading", { name: "Waiting for your partner…" }),
  ).toBeVisible();
  const newURL = pair.host.url();
  const reply = pair.host.waitForResponse((response) =>
    response.url().endsWith(`/api/games/${pair.id}/rematch`),
  );
  release();
  await reply;
  await pair.host.evaluate(
    () => new Promise((resolve) => setTimeout(resolve, 0)),
  );
  await expect(pair.host).toHaveURL(newURL);
  await expect(
    pair.host.getByRole("heading", { name: "Waiting for your partner…" }),
  ).toBeVisible();
  await expect(pair.host.locator(".result-card")).toHaveCount(0);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});

// Inspect the real timelines, retaining native playback rather than mocking it.
async function inspectRulesMotion(page) {
  await page.evaluate(() => {
    window.rulesMotion = [];
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...args) {
      const animation = animate.apply(this, args);
      if (this.closest(".rules-demo")) {
        animation.pause();
        window.rulesMotion.push({ animation, node: this });
      }
      return animation;
    };
  });
}

async function seekRulesDemo(page, demo, fraction) {
  await page.evaluate(
    ({ demo, fraction }) => {
      for (const { animation, node } of window.rulesMotion) {
        if (
          node.closest(".rules-demo").dataset.demo === demo &&
          animation.playState !== "idle"
        ) {
          animation.currentTime =
            animation.effect.getTiming().duration * fraction;
        }
      }
    },
    { demo, fraction },
  );
}

async function finishRulesDemo(page, demo) {
  await page.evaluate((demo) => {
    for (const { animation, node } of window.rulesMotion) {
      if (
        node.closest(".rules-demo").dataset.demo === demo &&
        animation.playState !== "idle"
      )
        animation.finish();
    }
  }, demo);
}

async function openRulesDemo(page, demo) {
  const figure = page.locator(`.rules-demo[data-demo="${demo}"]`);
  await figure.scrollIntoViewIfNeeded();
  await expect
    .poll(() =>
      figure.evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBeGreaterThan(0);
  return figure;
}

test("rules guide has friendly cards, complete details and keyboard closing", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  const trigger = page.getByRole("button", { name: "How to play" });
  await trigger.click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.locator(".rules-card")).toHaveCount(5);
  await expect(dialog).toContainText("Two players, one cozy quilt.");
  await expect(dialog).toContainText("Moves are final", { ignoreCase: true });
  await expect(dialog).toContainText("all eight cats");
  await dialog.getByText("More about nudges", { exact: true }).click();
  await expect(dialog).toContainText("blocked");
  await expect(dialog).toContainText("never chain");
  await dialog.getByText("More about growing cats", { exact: true }).click();
  await expect(dialog).toContainText("horizontal, vertical, or diagonal");
  await expect(dialog).toContainText("mix kittens and cats");
  await expect(dialog).toContainText("Confirm selection");
  await expect(dialog).toContainText("eight of your pieces");
  await expect(dialog).toContainText("tap an adult cat to return it");
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.keyboard.press("Escape");
  await expect(dialog).not.toBeVisible();
  await expect(trigger).toBeFocused();
  await trigger.click();
  await dialog.getByRole("button", { name: "Got it—let’s play" }).click();
  await expect(dialog).not.toBeVisible();
  await expect(trigger).toBeFocused();
});

test("rules guide plays visible examples once and Replay restarts real motion", async ({
  page,
}) => {
  await page.goto("/");
  await inspectRulesMotion(page);
  expect(await page.evaluate(() => window.rulesMotion.length)).toBe(0);
  await page.getByRole("button", { name: "How to play" }).click();
  const place = await openRulesDemo(page, "place");
  const kitten = place.locator('[data-rules-piece="placed"]');
  const cell = await place
    .locator('[data-column="2"][data-row="2"]')
    .boundingBox();
  await seekRulesDemo(page, "place", 0.02);
  expect((await kitten.boundingBox()).y).toBeLessThan(cell.y - 5);
  await seekRulesDemo(page, "place", 0.3);
  expect(Math.abs((await kitten.boundingBox()).y - cell.y)).toBeLessThan(3);
  expect(
    await page
      .locator('.rules-demo[data-demo="win"]')
      .evaluate((node) => node.getAnimations({ subtree: true }).length),
  ).toBe(0);
  await finishRulesDemo(page, "place");
  await expect(place.getByRole("button", { name: /Replay/ })).toBeEnabled();
  const count = await page.evaluate(() => window.rulesMotion.length);
  await page.locator('.rules-demo[data-demo="win"]').scrollIntoViewIfNeeded();
  await place.scrollIntoViewIfNeeded();
  expect(
    await place.evaluate(
      (node) => node.getAnimations({ subtree: true }).length,
    ),
  ).toBe(0);
  await place.getByRole("button", { name: /Replay/ }).click();
  await expect
    .poll(() => page.evaluate(() => window.rulesMotion.length))
    .toBeGreaterThan(count);
  await seekRulesDemo(page, "place", 0.02);
  expect((await kitten.boundingBox()).y).toBeLessThan(cell.y - 5);
  expect(
    await page.evaluate(() =>
      window.rulesMotion.every(
        ({ animation }) => animation.effect.getTiming().duration <= 4000,
      ),
    ),
  ).toBe(true);
});

test("rules guide demonstrates simultaneous nudges and a legal graduation", async ({
  page,
}, testInfo) => {
  await page.goto("/");
  await inspectRulesMotion(page);
  await page.getByRole("button", { name: "How to play" }).click();
  const nudge = await openRulesDemo(page, "nudge");
  const edge = nudge.locator('[data-rules-piece="edge"]');
  const down = nudge.locator('[data-rules-piece="down"]');
  const diagonal = nudge.locator('[data-rules-piece="diagonal"]');
  await seekRulesDemo(page, "nudge", 0.2);
  const before = await Promise.all(
    [edge, down, diagonal].map((node) => node.boundingBox()),
  );
  await seekRulesDemo(page, "nudge", 0.35);
  const during = await Promise.all(
    [edge, down, diagonal].map((node) => node.boundingBox()),
  );
  expect(during[0].x).toBeLessThan(before[0].x - 5);
  expect(during[1].y).toBeGreaterThan(before[1].y + 5);
  expect(during[2].x).toBeGreaterThan(before[2].x + 5);
  expect(during[2].y).toBeGreaterThan(before[2].y + 5);
  await finishRulesDemo(page, "nudge");
  const quilt = await nudge.locator(".rules-demo-quilt").boundingBox();
  expect((await edge.boundingBox()).y).toBeGreaterThan(quilt.y + quilt.height);

  const grow = await openRulesDemo(page, "grow");
  await seekRulesDemo(page, "grow", 0.5);
  for (const [name, x] of [
    ["first", 1],
    ["second", 2],
    ["third", 3],
  ]) {
    const piece = await grow
      .locator(`[data-rules-piece="${name}"]`)
      .boundingBox();
    const target = await grow
      .locator(`[data-column="${x}"][data-row="2"]`)
      .boundingBox();
    expect(Math.abs(piece.x - target.x)).toBeLessThan(3);
    expect(Math.abs(piece.y - target.y)).toBeLessThan(3);
    await expect(
      grow.locator(`[data-rules-piece="${name}"] [src="/cat.svg"]`),
    ).toHaveCSS("opacity", "1");
    await expect(
      grow.locator(`[data-rules-piece="${name}"] [src="/adult.svg"]`),
    ).toHaveCSS("opacity", "0");
  }
  await page.screenshot({
    path: `test-results/${testInfo.project.name}-rules-growing-line.png`,
  });
  await seekRulesDemo(page, "grow", 0.75);
  await expect(
    grow.locator('[data-rules-piece="first"] [src="/adult.svg"]'),
  ).toHaveCSS("opacity", "1");
  await expect(
    grow.locator('[data-rules-piece="first"] [src="/cat.svg"]'),
  ).toHaveCSS("opacity", "0");
  await finishRulesDemo(page, "grow");
  await page.screenshot({
    path: `test-results/${testInfo.project.name}-rules-grown-pool.png`,
  });
  const growQuilt = await grow.locator(".rules-demo-quilt").boundingBox();
  for (const name of ["first", "second", "third"]) {
    const piece = grow.locator(`[data-rules-piece="${name}"]`);
    expect((await piece.boundingBox()).y).toBeGreaterThan(
      growQuilt.y + growQuilt.height,
    );
    await expect(piece.locator('[src="/adult.svg"]')).toHaveCSS("opacity", "1");
    await expect(piece.locator('[src="/cat.svg"]')).toHaveCSS("opacity", "0");
  }
});

test("rules guide shows adult strength and leaves a winning cat line on the quilt", async ({
  page,
}, testInfo) => {
  await page.goto("/");
  await inspectRulesMotion(page);
  await page.getByRole("button", { name: "How to play" }).click();
  const grown = await openRulesDemo(page, "grown");
  const standing = grown.locator('[data-rules-piece="standing"]');
  await seekRulesDemo(page, "grown", 0.02);
  const start = await standing.boundingBox();
  await seekRulesDemo(page, "grown", 0.45);
  expect(await standing.boundingBox()).toEqual(start);
  const moving = grown.locator('[data-rules-piece="adult-neighbor"]');
  await seekRulesDemo(page, "grown", 0.55);
  const old = await moving.boundingBox();
  await seekRulesDemo(page, "grown", 0.9);
  expect((await moving.boundingBox()).x).toBeGreaterThan(old.x + 5);
  await finishRulesDemo(page, "grown");
  await page.screenshot({
    path: `test-results/${testInfo.project.name}-rules-adult-strength.png`,
  });
  const win = await openRulesDemo(page, "win");
  await finishRulesDemo(page, "win");
  await page.screenshot({
    path: `test-results/${testInfo.project.name}-rules-winning-line.png`,
  });
  for (const [name, x] of [
    ["first", 1],
    ["second", 2],
    ["third", 3],
  ]) {
    const piece = win.locator(`[data-rules-piece="${name}"]`);
    const box = await piece.boundingBox();
    const target = await win
      .locator(`[data-column="${x}"][data-row="2"]`)
      .boundingBox();
    expect(Math.abs(box.x - target.x)).toBeLessThan(3);
    expect(Math.abs(box.y - target.y)).toBeLessThan(3);
    await expect(piece.locator("img")).toHaveAttribute("src", "/adult.svg");
  }
});

test("rules guide cancels hidden or closed examples and respects live reduced motion", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/");
  await inspectRulesMotion(page);
  const trigger = page.getByRole("button", { name: "How to play" });
  await trigger.click();
  const place = await openRulesDemo(page, "place");
  await page.locator('.rules-demo[data-demo="grow"]').scrollIntoViewIfNeeded();
  await expect
    .poll(() =>
      place.evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBe(0);
  await page.getByRole("button", { name: "Close rules" }).click();
  await expect
    .poll(() =>
      page
        .locator("#rules-dialog")
        .evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBe(0);
  await trigger.click();
  await openRulesDemo(page, "place");
  await page.evaluate(() => {
    Object.defineProperty(document, "hidden", {
      value: true,
      configurable: true,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect
    .poll(() =>
      place.evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBe(0);
  await page.evaluate(() => {
    delete document.hidden;
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await place.getByRole("button", { name: /Replay/ }).click();
  await expect
    .poll(() =>
      place.evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBeGreaterThan(0);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect
    .poll(() =>
      page
        .locator("#rules-dialog")
        .evaluate((node) => node.getAnimations({ subtree: true }).length),
    )
    .toBe(0);
  await expect(page.locator(".rules-replay:visible")).toHaveCount(0);
  await expect(place.locator(".rules-demo-arrows")).toBeVisible();
  await page.getByRole("button", { name: "Close rules" }).click();
  await trigger.click();
  expect(
    await page
      .locator("#rules-dialog")
      .evaluate((node) => node.getAnimations({ subtree: true }).length),
  ).toBe(0);
  expect(errors).toEqual([]);
});

test("rules guide fits phones and desktop while an active game stays unchanged", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  const before = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  await pair.host.emulateMedia({ reducedMotion: "reduce" });
  const desktopContext = await browser.newContext({
    viewport: { width: 960, height: 844 },
    isMobile: false,
    hasTouch: false,
    reducedMotion: "reduce",
  });
  const desktop = await desktopContext.newPage();
  desktop.on("pageerror", (error) => pair.errors.push(error.message));
  await desktop.goto("/");
  for (const [page, width] of [
    [pair.host, 320],
    [pair.host, 390],
    [desktop, 960],
  ]) {
    await page.setViewportSize({ width, height: 844 });
    await page.getByRole("button", { name: "How to play" }).click();
    const dialog = page.locator("#rules-dialog");
    await expect(dialog.locator(".rules-card")).toHaveCount(5);
    const close = page.getByRole("button", { name: "Close rules" });
    const top = await close.boundingBox();
    await dialog
      .getByRole("button", { name: "Got it—let’s play" })
      .scrollIntoViewIfNeeded();
    const bottom = await close.boundingBox();
    expect(Math.abs(top.y - bottom.y)).toBeLessThan(2);
    expect(
      await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth),
    ).toBe(true);
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBeLessThanOrEqual(width);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    await dialog.evaluate((node) => {
      node.scrollTop = 0;
    });
    await page.screenshot({
      path: `test-results/${testInfo.project.name}-rules-${width}.png`,
    });
    await close.click();
  }
  const after = await (
    await pair.host.request.get(`/api/games/${pair.id}`)
  ).json();
  expect(after.game).toEqual(before.game);
  expect(pair.errors).toEqual([]);
  await desktopContext.close();
  await pair.hostContext.close();
  await pair.guestContext.close();
});

test("post-game review grades both players and replays alternatives read-only", async ({
  browser,
}, testInfo) => {
  const pair = await createPair(browser);
  const { host, guest, id } = pair;
  for (const page of [host, guest])
    await page.emulateMedia({ reducedMotion: "reduce" });
  const url = `/api/games/${id}`;
  const initial = (await (await host.request.get(url)).json()).game;
  const [first, second] = initial.state.turn ? [guest, host] : [host, guest];
  await expect(host.locator("#analyze")).toHaveCount(0);
  await first.getByRole("button", { name: "A2: Empty", exact: true }).click();
  await expect(second.locator(".board-footnote")).toContainText("MOVE 1");
  await second.getByRole("button", { name: "F6: Empty", exact: true }).click();
  await expect(first.locator(".board-footnote")).toContainText("MOVE 2");
  await first.getByRole("button", { name: "C2: Empty", exact: true }).click();
  await expect(second.locator(".board-footnote")).toContainText("MOVE 3");
  await second.getByRole("button", { name: "D3: Empty", exact: true }).click();
  await expect(first.locator(".board-footnote")).toContainText("MOVE 4");
  await resignGuest(pair);
  const saved = (await (await host.request.get(url)).json()).game;
  await host.locator("#analyze").click();
  await expect(host.locator(".review-progress")).toContainText("4 of 4", {
    timeout: 15000,
  });
  await expect(host.locator(".review-details")).toContainText("Best found");
  await expect(host.locator(".piece")).toHaveCount(0);
  await host.locator("#review-played").click();
  await expect(host.locator(".piece")).toHaveCount(1);
  await host.locator("#review-next").click();
  await expect(host.locator("h1")).toContainText("Reviewing move 2");
  await host.locator("#review-best").click();
  await expect(host.locator("#replay-status")).toContainText("Suggested");
  await expect(host.locator(".square.available")).toHaveCount(0);
  await expect(guest.locator(".cat-party")).toBeVisible();
  await host.screenshot({
    path: `test-results/${testInfo.project.name}-analysis.png`,
    fullPage: true,
  });
  expect((await new AxeBuilder({ page: host }).analyze()).violations).toEqual(
    [],
  );
  await host.locator("#review-select").selectOption("3");
  await expect(host.locator(".review-details")).toContainText("A2 and B1");
  await host.locator("#review-chart").click({ position: { x: 2, y: 10 } });
  await expect(host.locator("h1")).toContainText("Reviewing move 1");
  await host.locator("#replay-return").click();
  await expect(host.locator(".cat-party")).toBeVisible();
  expect((await (await host.request.get(url)).json()).game).toEqual(saved);
  expect(pair.errors).toEqual([]);
  await pair.hostContext.close();
  await pair.guestContext.close();
});
