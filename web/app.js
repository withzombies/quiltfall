import {
  acceptSnapshot,
  canPlace,
  catSupply,
  cellLabel,
  decisionPlayer,
  poolCounts,
  replayFrames,
  turnMessage,
} from "./state.mjs";

const root = document.querySelector("#app");
const notice = document.querySelector("#notice");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
let me = null;
let current = null;
let gameId = null;
let source = null;
let connected = false;
let connectionState = "connecting";
let retryTimer;
let retryStep = 0;
let connectionEpoch = 0;
let authorizedView = false;
let verification = null;
let busy = false;
let animating = false;
let motionController = null;
let idleTimers = [];
let routeEpoch = 0;
let selectedKind = "kitten";
let selectedOption = 0;
let updates = Promise.resolve();
let noticeTimer;
let historyTab = "active";
let showFinalQuilt = false;
let replay = null;

function escape(value) {
  return String(value ?? "").replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
}

function message(text) {
  notice.textContent = text;
  notice.hidden = false;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => {
    notice.hidden = true;
  }, 5000);
}

async function api(path, payload) {
  const response = await fetch(path, {
    method: payload === undefined ? "GET" : "POST",
    headers: { "Content-Type": "application/json" },
    cache: "no-store",
    credentials: "same-origin",
    // A refresh immediately after confirming a move must not cancel its POST.
    keepalive: payload !== undefined && path.endsWith("/actions"),
    signal: AbortSignal.timeout(path.includes("/analysis/") ? 30000 : 5000),
    ...(payload === undefined ? {} : { body: JSON.stringify(payload) }),
  });
  const data = await response
    .json()
    .catch(() => ({ error: "Could not read the server response." }));
  if (!response.ok) {
    const error = new Error(
      data.error || "That did not work. Please try again.",
    );
    error.status = response.status;
    error.current = data.current;
    error.code = data.code;
    throw error;
  }
  return data;
}

async function loadProfile(epoch = routeEpoch) {
  try {
    const profile = await api("/api/me");
    if (epoch === routeEpoch) me = profile;
  } catch (error) {
    if (error.code === "session_missing") {
      if (epoch === routeEpoch) me = null;
    } else throw error;
  }
}

function cat(kind, owner, canIdle = false) {
  const src = kind === "cat" ? "/adult.svg" : "/cat.svg";
  const image = `<img src="${src}" class="cat owner-${owner} ${canIdle ? "idle-cat" : ""}" alt="" draggable="false">`;
  return canIdle ? image + restingCat(kind, owner) : image;
}

function restingCat(kind, owner) {
  // Use the same face with sleepy eyelids, and move the paws independently.
  const paw = `<path d="M-10 0c0-13 20-13 20 0 0 9-20 9-20 0Z" fill="#f6cda6"/>
    <path d="M-3 2v4m6-4v4" stroke-width="2"/>`;
  return `<svg class="cat owner-${owner} resting" viewBox="0 0 100 100" aria-hidden="true" fill="none" stroke="#705044" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
    <use class="raised-tail" href="#${kind}-tail"/>
    <use class="haunches" href="#${kind}-haunches"/>
    <use class="sleepy-head" href="#${kind}-sleepy-head"/>
    <g transform="translate(34 86)"><g class="paw">${paw}</g></g>
    <g transform="translate(66 86)"><g class="paw right-paw">${paw}</g></g>
    <g class="curled-tail">
      <path d="M80 60C106 85 69 101 35 91C25 88 29 75 38 78C60 83 78 81 76 68" fill="#df9e6c"/>
      <path d="M50 83l-1 8m15-8 1 7m12-12 4 5" stroke="#bd7c51" stroke-width="4"/>
    </g>
    <path class="snooze" d="M72 22h7l-7 7h7m3-21h11L82 19h11" stroke-width="3.5"/>
  </svg>`;
}

function date(seconds) {
  return new Date(seconds * 1000).toLocaleDateString(undefined, {
    month: "short",
    day: "numeric",
  });
}

function form(kind) {
  const joining = kind === "join";
  return `<form id="name-form">
    <label class="field-label" for="player-name">Your name</label>
    <input id="player-name" name="name" maxlength="32" required autocomplete="nickname" placeholder="e.g. Roo" value="${escape(me?.player.name ?? "")}" ${me ? "readonly" : ""}>
    <button class="button wide" type="submit">${joining ? "Join the quilt" : "Start a game"} <span aria-hidden="true">→</span></button>
    <p class="form-note">${me ? "Remembered on this browser. Ready when you are." : "Just an invite link. No sign-up."}</p>
  </form>`;
}

function bindNameForm(joining = false) {
  document
    .querySelector("#name-form")
    .addEventListener("submit", async (event) => {
      event.preventDefault();
      const epoch = routeEpoch;
      const button = event.target.querySelector("button");
      button.disabled = true;
      const name = document.querySelector("#player-name").value.trim();
      try {
        const snapshot = await api(
          joining ? `/api/games/${gameId}/join` : "/api/games",
          { name },
        );
        if (epoch !== routeEpoch) return;
        verification = {
          id: snapshot.game.id,
          player: snapshot.game.players[snapshot.you].id,
          you: snapshot.you,
        };
        history.pushState({}, "", `/game/${snapshot.game.id}`);
        await route();
      } catch (error) {
        if (epoch !== routeEpoch) return;
        message(
          error.message || "Could not reach the server. Please try again.",
        );
        button.disabled = false;
      }
    });
}

function renderHome() {
  root.setAttribute("aria-busy", "false");
  root.innerHTML = `<section class="home-hero">
    <div class="hero-copy animate__animated animate__fadeInUp"><span class="eyebrow">CATS. QUILTS. FRIENDLY RIVALRY.</span>
      <h1>A little strategy.<br><em>A lot of cats.</em></h1>
      <p>Make room on the quilt. Grow your kittens into cats, line them up, and give your favorite person a gentle nudge.</p>
    </div>
    <img class="hero-art" src="/hero.svg" alt="Orange and sage cats relaxing on a patchwork quilt">
  </section>
  <section class="home-lower animate__animated animate__fadeIn">
    <div class="card"><h2>Pull up a quilt.</h2><p class="small">A cozy little game for you and your person.</p>${form("create")}</div>
    <div class="games-panel"><span class="eyebrow">YOUR LITTLE RIVALRY</span><h2 style="margin-top:10px">${me ? `Welcome back, ${escape(me.player.name)}.` : "Good games stay with you."}</h2>
      <div class="stats"><div class="stat"><strong>${me?.stats.played ?? 0}</strong><span>Games</span></div><div class="stat"><strong>${me?.stats.wins ?? 0}</strong><span>Wins</span></div><div class="stat"><strong>${me?.stats.losses ?? 0}</strong><span>Losses</span></div></div>
      <div class="tabs" role="tablist" aria-label="Your games"><button class="tab ${historyTab === "active" ? "selected" : ""}" data-tab="active" role="tab" aria-selected="${historyTab === "active"}">On the quilt${me?.active.length ? ` (${me.active.length})` : ""}</button><button class="tab ${historyTab === "history" ? "selected" : ""}" data-tab="history" role="tab" aria-selected="${historyTab === "history"}">Past games</button></div>
      <div id="game-list" role="tabpanel">${gameList()}</div>
    </div>
  </section>`;
  bindNameForm();
  document.querySelectorAll("[data-tab]").forEach((button) =>
    button.addEventListener("click", () => {
      historyTab = button.dataset.tab;
      renderHome();
    }),
  );
}

function gameList() {
  const games = me?.[historyTab] ?? [];
  if (!games.length)
    return `<p class="empty">${historyTab === "active" ? "Nothing on the quilt just yet.<br>Start a game and invite someone you like." : "Your finished games will land here.<br>Every win, every loss, every lovely rivalry."}</p>`;
  return games
    .map(
      (game) =>
        `<a class="game-row" href="/game/${escape(game.id)}"><span>${game.opponent ? `You &amp; ${escape(game.opponent)}` : "A quilt for two"}<small>${date(game.ended_at ?? game.created_at)}</small></span><span class="row-tag ${game.ended_at && !game.won ? "loss" : ""}">${game.ended_at ? (game.won ? "You won" : "They won") : game.opponent ? "Resume →" : "Invite →"}</span></a>`,
    )
    .join("");
}

function renderJoin() {
  root.setAttribute("aria-busy", "false");
  root.innerHTML = `<section class="join-page animate__animated animate__fadeIn"><img class="hero-art" src="/hero.svg" alt="Cats on a quilt"><div class="card"><span class="eyebrow">THERE’S ROOM FOR TWO</span><h1 style="margin-top:14px">You’re invited.</h1><p class="small">Find a comfy spot. Your partner is waiting.</p>${form("join")}</div></section>`;
  bindNameForm(true);
}

function renderError(error) {
  stopMotion();
  current = null;
  authorizedView = false;
  stopConnection();
  connectionState = "unavailable";
  root.setAttribute("aria-busy", "false");
  const session = [
    "session_missing",
    "session_invalid",
    "not_a_member",
  ].includes(error.code);
  const oldSession = !gameId && error.code === "session_invalid";
  const explanation = oldSession
    ? "This browser has an old session the server no longer recognizes. Try again to check it, or clear that old session to start a new game. Clearing it cannot recover earlier games."
    : session
      ? "This browser cannot resume your seat. Use the original browser with its game cookie. Try again if that cookie is available; entering a name cannot restore a seat."
      : error.status
        ? error.message
        : "Could not reach your game. Try again when your connection returns.";
  root.innerHTML = `<section class="join-page card"><h1>${session ? "Your game session is unavailable" : "Lost the thread?"}</h1><p class="small">${escape(explanation)}</p><button class="button" id="retry">Try again</button> ${oldSession ? '<button class="button secondary" id="clear-session">Clear old session</button>' : '<a class="button secondary" href="/">Your games</a>'}</section>`;
  document.querySelector("#retry").addEventListener("click", () => route());
  document
    .querySelector("#clear-session")
    ?.addEventListener("click", async (event) => {
      const epoch = routeEpoch;
      event.target.disabled = true;
      try {
        await api("/api/session/reset", { reset_invalid_session: true });
        if (epoch !== routeEpoch) return;
        verification = null;
        await route();
      } catch (resetError) {
        if (epoch !== routeEpoch) return;
        message(
          resetError.message || "Could not clear the old session. Try again.",
        );
        event.target.disabled = false;
      }
    });
}

function displayedSnapshot() {
  return replay
    ? { ...current, game: { ...current.game, state: replay.state } }
    : current;
}

function playerCard(owner) {
  const player = current.game.players[owner];
  const counts = poolCounts(displayedSnapshot(), owner);
  const active =
    !replay &&
    current.game.players.length === 2 &&
    current.game.state.phase.type !== "finished" &&
    decisionPlayer(current) === owner;
  return `<div class="player-card owner-${owner} ${active ? "active" : ""}"><div class="player-name"><i class="player-dot"></i><span>${escape(player?.name ?? "Your partner")}</span>${current.you === owner ? '<span class="you-tag">YOU</span>' : ""}</div><div class="player-pool">${player ? `${counts.kitten} ${counts.kitten === 1 ? "kitten" : "kittens"} · ${counts.cat} ${counts.cat === 1 ? "cat" : "cats"} in pool` : "Saving them a spot"}</div></div>`;
}

function position(node, pos) {
  node.style.left = `${(pos.x * 100) / 6}%`;
  node.style.top = `${(pos.y * 100) / 6}%`;
}

function actionName(action, before) {
  const square = ({ x, y }) => String.fromCharCode(65 + x) + (y + 1);
  if (action.type === "place")
    return (action.kind === "cat" ? "Cat " : "Kitten ") + square(action);
  return (
    (action.pieces.length === 1 ? "Retrieve " : "Graduate ") +
    action.pieces.map((id) => square(before.pieces[id].pos)).join(" · ")
  );
}

function scoreLabel(score, forced) {
  if (forced != null)
    return escape(current.game.players[forced].name) + " has a forced win";
  if (Math.abs(score) < 0.05) return "Even (0.0)";
  return (score > 0 ? "+" : "") + score.toFixed(1);
}

function placementLimit(n) {
  if (!n) return " on this turn";
  return n === 1 ? " in one placement" : " within " + n + " placements";
}

function winningOptions(row) {
  const a = row.analysis;
  const options = a.winning_choices;
  if (!options || options.length < 2) return "";
  const best = actionName(a.suggested, row.before);
  const played = actionName(row.action, row.before);
  const other = options
    .map((action) => actionName(action, row.before))
    .filter((name) => name !== best && name !== played);
  return other.length
    ? `<p>Also winning · ${other.map(escape).join(", ")}</p>`
    : "";
}

function reviewReason(row) {
  const a = row.analysis;
  const opponent = escape(current.game.players[1 - row.actor].name);
  const suggested = escape(actionName(a.suggested, row.before));
  const reply = a.winning_reply ?? a.forcing_reply;
  const replyLimit = a.played_forced_in - Number(row.action.type === "place");
  const counter = reply
    ? `${opponent} can ${a.winning_reply ? "win immediately" : "force a win within " + replyLimit + " placements"} with ${escape(actionName(reply, row.step.state))}.`
    : "";
  if (a.forced === row.actor) {
    if (a.only_winning_move && a.suggested_replies?.legal) {
      const n = a.suggested_replies.legal;
      const against = n === 1 ? "the only reply" : `all ${n} replies`;
      const played = escape(actionName(row.action, row.before));
      const refutation = counter ? ` After ${played}, ${counter}` : "";
      return `${suggested} is the only winning move. It wins${placementLimit(a.forced_in)} against ${against}.${refutation}`;
    }
    if (a.played_forced === row.actor) {
      if (row.step.state.phase.type === "finished")
        return "This move wins immediately.";
      const quicker =
        a.forced_in < a.played_forced_in
          ? ` ${suggested} wins${placementLimit(a.forced_in)}.`
          : "";
      return `This move forces a win${placementLimit(a.played_forced_in)} against every defense.${quicker}`;
    }
    return `${suggested} forces a win${placementLimit(a.forced_in)}. ${counter}`;
  }
  if (a.played_forced === 1 - row.actor) {
    if (a.forced === a.played_forced) {
      const delay =
        a.forced_in > a.played_forced_in
          ? ` The longest defense found starts with ${suggested} and lasts up to ${a.forced_in} placements.`
          : "";
      return `${counter || "The opponent can force a win."}${delay}`;
    }
    const warning = counter || "This choice allows a forced win.";
    // All proven losses tie for last place. Rank 2 therefore leaves
    // exactly one option without a proven loss, even if many moves tie.
    return a.rank === 2
      ? `${warning} ${suggested} is the only defense found.`
      : `${warning} The search found no forced loss after ${suggested}.`;
  }
  const played = a.played_replies;
  const best = a.suggested_replies;
  if (played && best && played.most_cats_gained > best.most_cats_gained) {
    const n = played.most_cats_gained;
    const action = escape(actionName(played.graduation_move, row.step.state));
    const alternative = best.graduations
      ? `After ${suggested}, the most they can gain is ${best.most_cats_gained}.`
      : `${suggested} prevents graduation on their next turn.`;
    return `${opponent} can gain ${n} adult ${n === 1 ? "cat" : "cats"} with ${action}. ${alternative}`;
  }
  if (
    played &&
    best &&
    played.threats > best.threats &&
    played.legal === best.legal
  )
    return `${suggested} cuts the number of replies that threaten a win from ${played.threats} to ${best.threats}.`;
  if (a.loss <= 1)
    return "Within one percentage point of the strongest choice found.";
  const count = (step, owner, test) =>
    step.state.pieces.filter((p) => p.owner === owner && test(p)).length;
  for (const side of [row.actor, 1 - row.actor]) {
    for (const [label, test] of [
      ["adult cats in total", (p) => p.kind === "cat"],
      ["pieces on the quilt", (p) => p.pos],
      [
        "pieces in the center",
        (p) => p.pos && [2, 3].includes(p.pos.x) && [2, 3].includes(p.pos.y),
      ],
    ]) {
      const before = count(row.step, side, test),
        after = count(a, side, test);
      if (side === row.actor ? after > before : before > after)
        return `The suggestion leaves ${escape(current.game.players[side].name)} with ${after} ${label} instead of ${before}.`;
    }
  }
  return "The suggested choice fared better across simulated replies.";
}

function cornerNote(row) {
  const pairs = [
    ["A2", "B1"],
    ["E1", "F2"],
    ["A5", "B6"],
    ["E6", "F5"],
  ];
  const owner = (state, square) =>
    state.pieces.find(
      ({ pos }) =>
        pos &&
        pos.x === square.charCodeAt(0) - 65 &&
        pos.y === Number(square[1]) - 1,
    )?.owner;
  for (const [state, label] of [
    [row.step.state, "The played move"],
    [row.analysis.state, "The suggestion"],
  ]) {
    for (const [a, b] of pairs) {
      const side = owner(state, a);
      if (side == null || owner(state, b) !== side) continue;
      if (owner(row.before, a) === side && owner(row.before, b) === side)
        continue;
      const name = escape(current.game.players[side].name);
      return `<p>${label} leaves ${name} on ${a} and ${b}. Those pieces touch, but neither end of that diagonal has room for a third piece.</p>`;
    }
  }
  return "";
}

function defenseNote(row) {
  const a = row.analysis;
  if (!a.suggested_only_reply || !a.suggested_replies) return "";
  const other = escape(current.game.players[1 - row.actor].name);
  const move = escape(actionName(a.suggested, row.before));
  const reply = escape(actionName(a.suggested_only_reply, a.state));
  return `<p>After ${move}, ${other} has ${a.suggested_replies.legal} replies. Only ${reply} avoids a proven loss.</p>`;
}

function reserveNote(row) {
  const a = row.analysis;
  if (a.forced === row.actor) {
    const playedWins = a.played_forced === row.actor;
    const move = playedWins ? row.action : a.suggested;
    const after = playedWins ? row.step.state : a.state;
    const other = 1 - row.actor;
    const { promoted, returned, active } = catSupply(row.before, after, other);
    if (promoted && returned) {
      const name = escape(current.game.players[other].name);
      const label = escape(actionName(move, row.before));
      return `<p>${label} gives ${name} ${promoted} new ${promoted === 1 ? "cat" : "cats"} and sends ${returned} existing ${returned === 1 ? "cat" : "cats"} back to reserve. That leaves ${active} ${active === 1 ? "cat" : "cats"} on the quilt for ${name}.</p>`;
    }
  }
  const played = catSupply(row.before, row.step.state, row.actor);
  const earned =
    a.played_forced === row.actor && played.promoted && played.returned;
  if (
    !earned &&
    (played.reserve ||
      a.loss <= 1 ||
      (a.forced === a.played_forced && a.forced != null))
  )
    return "";
  const { reserve, promoted, returned } = earned
    ? played
    : catSupply(row.before, a.state, row.actor);
  if (!reserve || (!promoted && !returned)) return "";
  const label = escape(
    actionName(earned ? row.action : a.suggested, row.before),
  );
  const gains = [];
  if (promoted)
    gains.push(`promotes ${promoted} ${promoted === 1 ? "kitten" : "kittens"}`);
  if (returned)
    gains.push(`brings back ${returned} ${returned === 1 ? "cat" : "cats"}`);
  return `<p>${label} ${gains.join(" and ")}, leaving ${reserve} adult ${reserve === 1 ? "cat" : "cats"} in reserve.${earned ? "" : " The played move leaves none."}</p>`;
}

function replyTable(row) {
  const a = row.analysis;
  const played = a.played_replies;
  const best = a.suggested_replies;
  if (!played || !best) return "";
  const compare =
    actionName(row.action, row.before) !== actionName(a.suggested, row.before);
  const types = [
    ["wins", "Win immediately"],
    ["graduations", "Gain cats"],
    ["threats", "Threaten a win"],
  ].filter(([key]) => played[key] || best[key]);
  if (!types.length) return "";
  const cell = (r, key) => `<td>${r[key]} / ${r.legal}</td>`;
  const name = escape(current.game.players[1 - row.actor].name);
  return `<table class="reply-table"><caption>Replies for ${name}</caption>
    <thead><tr><th scope="col">Outcome</th><th scope="col">Played</th>${compare ? '<th scope="col">Suggested</th>' : ""}</tr></thead>
    <tbody>${types.map(([key, label]) => `<tr><th scope="row">${label}</th>${cell(played, key)}${compare ? cell(best, key) : ""}</tr>`).join("")}</tbody></table>`;
}

function reviewRank(row) {
  const a = row.analysis;
  if (a.grade === "Forced loss") return `All ${a.alternatives} choices lose`;
  // All refuted moves share last place, even if one delays defeat for longer.
  if (a.played_forced === 1 - row.actor && a.rank < a.alternatives)
    return `Tied last · ${a.alternatives - a.rank + 1} of ${a.alternatives} lose`;
  return `Rank ${a.rank} of ${a.alternatives}`;
}

function reviewPanel(session) {
  const { rows, position: i } = session;
  const row = rows[i],
    a = row.analysis;
  const done = rows.filter((r) => r.analysis);
  const before = a && scoreLabel(a.score, a.forced);
  const after = a && scoreLabel(a.played_score, a.played_forced);
  const points = [
    rows[0].analysis?.score,
    ...rows.map((r) => r.analysis?.played_score),
  ];
  const x = (j) => (j * 300) / rows.length;
  const y = (v) => 36 - 3.3 * v;
  const path = points
    .map((v, j) =>
      v == null ? "" : `${points[j - 1] == null ? "M" : "L"}${x(j)} ${y(v)}`,
    )
    .join(" ");
  const marker = session.variant === "played" ? i + 1 : i;
  const chart = `<div class="review-legend"><span>+ ${escape(current.game.players[0].name)}</span><span>− ${escape(current.game.players[1].name)}</span></div>
  <svg id="review-chart" viewBox="0 0 300 72" preserveAspectRatio="none" aria-hidden="true">
  <path fill="#f7e5d9" d="M0 0H300V36H0Z"/><path fill="#e5ecdf" d="M0 36H300V72H0Z"/>
  <path d="M0 36H300" stroke="#898371" stroke-dasharray="3 3"/>
  <path d="${path}" fill="none" stroke="#424637" stroke-width="1.8" stroke-linejoin="round"/>
  <path d="M${x(marker)} 0v72" stroke="#584331"/>
  ${points[marker] == null ? "" : `<circle cx="${x(marker)}" cy="${y(points[marker])}" r="3.4" fill="#584331"/>`}
  </svg>`;
  const summary =
    done.length === rows.length
      ? current.game.players
          .map((p, seat) => {
            const decisions = rows.filter((r) => r.actor === seat);
            if (!decisions.length) return "";
            const worst = decisions.reduce((b, r) =>
              r.analysis.loss > b.analysis.loss ? r : b,
            );
            const avg =
              decisions.reduce((sum, r) => sum + r.analysis.loss, 0) /
              decisions.length;
            const misses = decisions.filter(
              (r) =>
                r.analysis.grade === "Mistake" ||
                r.analysis.grade === "Blunder",
            ).length;
            return `<div class="review-player"><b>${escape(p.name)}</b> · ${(100 - avg).toFixed(1)}% accuracy · ${misses} major ${misses === 1 ? "error" : "errors"} ${worst.analysis.loss > 1 ? `<button class="text-button" data-jump="${rows.indexOf(worst)}">Largest loss · move ${worst.step.state.move_count}</button>` : ""}</div>`;
          })
          .join("")
      : "";
  return `<div class="review-nav"><button id="review-prev" class="text-button" ${i === 0 ? "disabled" : ""}>← Prev</button>
  <select id="review-select" aria-label="Review decision">${rows.map((r, j) => `<option value="${j}" ${i === j ? "selected" : ""}>${r.step.state.move_count} · ${escape(actionName(r.action, r.before))} ${r.analysis ? " · " + r.analysis.grade : ""}</option>`).join("")}</select>
  <button id="review-next" class="text-button" ${i === rows.length - 1 ? "disabled" : ""}>Next →</button></div>
  <div class="review-details">${
    a
      ? `<div class="review-verdict"><strong>${a.grade}</strong><span>${reviewRank(row)}</span></div>
  <div class="review-score">Advantage · ${before === after ? after : `${before} → ${after}`}</div>
  <p>${reviewReason(row)}</p>${winningOptions(row)}${reserveNote(row)}${defenseNote(row)}${cornerNote(row)}
  <div>Best found · <b>${escape(actionName(a.suggested, row.before))}</b> · ${a.loss.toFixed(1)} pp lost</div>`
      : "Evaluating this decision…"
  }${a ? replyTable(row) : ""}</div>
  <div class="replay-controls"><button class="button secondary" id="review-played">Replay move</button><button class="button" id="review-best" ${a ? "" : "disabled"}>Show best move</button></div>
  ${chart}
  <div class="review-progress">${rows[0].before.move_count ? "Partial history · " : ""}${done.length} of ${rows.length} decisions analyzed${session.failed ? ' · <button class="text-button" id="review-retry">Retry</button>' : ""}</div>
  ${summary}
  <details><summary>How to read the review</summary><p>Above zero favors ${escape(current.game.players[0].name)}. Below zero favors ${escape(current.game.players[1].name)}. The scale runs from −10 to +10. Each point after the opening shows the move played. Tap the graph or choose a decision to inspect it. The card compares the best move found with the move played from that position.</p><p>Reply counts show how many legal placements win, gain adult cats or threaten a win on the following turn if left alone. A reply may do more than one. A threat can still be blocked.</p><p>The engine uses familiar cat formations to suggest attacks. It calls a win forced only after checking every legal defense and graduation choice. The limit counts placements by both players, including the selected placement. A shorter win can also exist. If all choices lose, the grade is Forced loss and the player loses no further points. The search can miss deeper wins.</p><p>Estimates combine the strongest reply found with simulated play. The model learned from bot games. Five percentage points (pp) of winning chances equal one point on the graph. Accuracy is 100 minus the average pp lost per decision. Choices within one percentage point share credit. Major errors include mistakes and blunders. Close rankings can change with deeper search. Resignation is ungraded.</p></details>
  <button class="text-button" id="replay-return">Back to result</button>`;
}

function drawReview() {
  const session = replay;
  const panel = root.querySelector("#review");
  if (!session?.rows || !panel) return;
  const focus = panel.contains(document.activeElement)
    ? document.activeElement.id
    : null;
  const open = panel.querySelector("details")?.open;
  const updated = document.createElement("template");
  updated.innerHTML = reviewPanel(session);
  const nav = panel.querySelector(".review-nav");
  if (nav) {
    const incoming = updated.content.querySelector(".review-nav");
    const options = nav.querySelectorAll("option");
    incoming.querySelectorAll("option").forEach((option, i) => {
      if (options[i].textContent !== option.textContent)
        options[i].textContent = option.textContent;
    });
    incoming.remove();
    while (nav.nextSibling) nav.nextSibling.remove();
  }
  panel.append(updated.content);
  panel.querySelector("details").open = !!open;
  const go = (i, variant = "before") =>
    showDecision(session.rows, i, variant, session.failed);
  panel.querySelector("#review-prev").onclick = () => go(session.position - 1);
  panel.querySelector("#review-next").onclick = () => go(session.position + 1);
  panel.querySelector("#review-select").onchange = (e) =>
    go(Number(e.target.value));
  panel.querySelector("#review-chart").onclick = (e) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const index = Math.round(
      ((e.clientX - rect.left) / rect.width) * session.rows.length,
    );
    if (index === session.rows.length) go(index - 1, "played");
    else go(index);
  };
  for (const jump of panel.querySelectorAll("[data-jump]"))
    jump.onclick = () => go(Number(jump.dataset.jump));
  panel.querySelector("#review-played").onclick = () =>
    go(session.position, "played");
  panel.querySelector("#review-best").onclick = () =>
    go(session.position, "best");
  panel.querySelector("#replay-return").onclick = returnToLive;
  panel
    .querySelector("#review-retry")
    ?.addEventListener("click", () => loadScores(session.rows));
  if (focus && focus !== document.activeElement.id)
    document.getElementById(focus)?.focus({ preventScroll: true });
}

async function showDecision(rows, i, variant = "before", failed = false) {
  const row = rows[i];
  if (!row) return;
  const focus = document.activeElement.id;
  stopMotion();
  const step = variant === "best" ? row.analysis : row.step;
  const action = variant === "best" ? row.analysis.suggested : row.action;
  const recording = { before: row.before, steps: [step] };
  const controller = new AbortController();
  const label =
    variant === "best"
      ? "Suggested"
      : variant === "played"
        ? "Played"
        : "Before";
  const session = {
    rows,
    highlights:
      action.type === "place"
        ? [action]
        : action.pieces.map((id) => row.before.pieces[id].pos),
    position: i,
    variant,
    failed,
    recording,
    controller,
    state: row.before,
    label: `${label} · ${current.game.players[row.actor].name} · ${actionName(action, row.before)}`,
  };
  replay = session;
  renderGame();
  const restore = () =>
    (
      document.getElementById(focus) ?? document.getElementById("review-select")
    )?.focus({ preventScroll: true });
  restore();
  if (variant === "before") return;
  if (!reducedMotion.matches) {
    animating = true;
    try {
      await animateEffects(
        {
          ...current,
          game: { ...current.game, state: step.state },
          effects: step.effects,
        },
        controller.signal,
      );
    } catch {
      if (!controller.signal.aborted)
        message("Showing the result without animation.");
    }
    if (replay !== session) return;
    animating = false;
  }
  session.state = step.state;
  renderGame();
  restore();
}

async function loadScores(rows) {
  const id = gameId;
  replay.failed = false;
  try {
    while (replay?.rows === rows) {
      const row = rows[replay.position].analysis
        ? rows.find((r) => !r.analysis)
        : rows[replay.position];
      if (!row) return;
      row.analysis = await api(`/api/games/${id}/analysis/${row.revision}`);
      if (replay?.rows === rows) drawReview();
    }
  } catch {
    if (replay?.rows === rows) {
      replay.failed = true;
      drawReview();
    }
  }
}

async function analyzeGame(event) {
  const game = current.game;
  event.currentTarget.disabled = true;
  try {
    const history = await api(`/api/games/${game.id}/history`);
    if (current?.game !== game || replay) return;
    const rows = history.filter((r) => r.action.type !== "resign");
    if (!rows.length) {
      message("No recorded moves are available for this game.");
      return;
    }
    showDecision(rows, 0);
    loadScores(rows);
  } catch (error) {
    message(error.message);
  } finally {
    const button = root.querySelector("#analyze");
    if (button) button.disabled = false;
  }
}

function replayControls() {
  if (replay?.rows)
    return '<section id="review" aria-label="Game analysis"></section>';
  if (replay) {
    return `<div class="replay-controls" role="group" aria-label="Move replay"><button class="button secondary" id="replay-return">Return to live</button>${reducedMotion.matches && replay.index < replay.frames.length - 1 ? '<button class="button" id="replay-next">Next step</button>' : ""}</div>`;
  }
  return current.game.last_move?.steps.length
    ? `<div class="replay-controls"><button class="text-button" id="replay-last-move" ${busy || animating ? "disabled" : ""}><span aria-hidden="true">↻</span> Replay last move</button></div>`
    : "";
}

function bindReplayControls() {
  if (replay?.rows) {
    drawReview();
    return;
  }
  root.querySelector("#analyze")?.addEventListener("click", analyzeGame);
  root
    .querySelector("#replay-last-move")
    ?.addEventListener("click", startReplay);
  root.querySelector("#replay-return")?.addEventListener("click", returnToLive);
  root.querySelector("#replay-next")?.addEventListener("click", () => {
    if (!replay || !reducedMotion.matches) return;
    const frame = replay.frames[replay.index + 1];
    if (!frame) return;
    replay.index++;
    replay.state = frame.state;
    replay.label = frame.label;
    renderGame();
    (
      root.querySelector("#replay-next") ?? root.querySelector("#replay-return")
    )?.focus({ preventScroll: true });
  });
}

function returnToLive() {
  if (!replay) return;
  const review = !!replay.rows;
  stopMotion();
  renderGame();
  root
    .querySelector(review ? "#analyze" : "#replay-last-move")
    ?.focus({ preventScroll: true });
}

async function startReplay() {
  const recording = current?.game.last_move;
  if (!recording?.steps.length || busy || animating || replay) return;
  const controller = new AbortController();
  const frames = replayFrames(recording);
  const session = {
    recording,
    controller,
    frames,
    index: 0,
    state: frames[0].state,
    label: frames[0].label,
  };
  replay = session;
  if (current.game.state.phase.type === "finished") showFinalQuilt = true;
  renderGame();
  root.querySelector("#replay-return")?.focus({ preventScroll: true });
  if (reducedMotion.matches) return;
  motionController = controller;
  try {
    for (const step of recording.steps) {
      if (replay !== session || controller.signal.aborted) return;
      session.label = "Playing the move";
      renderGame();
      animating = true;
      lockMoves();
      await animateEffects(
        {
          ...current,
          game: { ...current.game, state: step.state },
          effects: step.effects,
        },
        controller.signal,
      );
      if (replay !== session || controller.signal.aborted) return;
      animating = false;
      session.state = step.state;
      renderGame();
    }
  } catch {
    if (!controller.signal.aborted)
      message("Could not finish the replay. Back to the live quilt.");
  } finally {
    if (replay === session) returnToLive();
  }
}

function renderRematchControls() {
  const area = root.querySelector(".rematch-controls");
  if (!area) return;
  const key = `${current.game.revision}:${busy}:${connected}`;
  if (area.dataset.controlsKey === key) return;
  area.dataset.controlsKey = key;
  const { requested_by, game_id } = current.game.rematch;
  const partner = current.game.players[1 - current.you].name;
  const disabled = busy || !connected ? "disabled" : "";
  const button = (action, label, secondary = false) =>
    `<button class="button ${secondary ? "secondary" : ""}" data-rematch-action="${action}" ${disabled}>${escape(label)}</button>`;
  if (game_id) {
    area.innerHTML = `<a class="button wide" href="/game/${escape(game_id)}">Open next game <span aria-hidden="true">→</span></a>`;
  } else if (requested_by === current.you) {
    area.innerHTML = `<p class="rematch-status">Waiting for ${escape(partner)}…</p>${button("cancel", "Cancel offer", true)}`;
  } else if (requested_by !== null) {
    area.innerHTML = `<p class="rematch-status">${escape(partner)} wants another round</p><div class="rematch-actions">${button("accept", "Play again")}${button("decline", "Not now", true)}</div>`;
  } else {
    area.innerHTML = button("request", `Play again with ${partner}`);
  }
  area.querySelectorAll("[data-rematch-action]").forEach((node) => {
    node.addEventListener("click", () =>
      submit(node.dataset.rematchAction, "rematch"),
    );
  });
}

function renderResult() {
  const { state, players, id } = current.game;
  // A finished board stays immutable while rematch offers advance its revision.
  if (root.querySelector(".result-card")?.dataset.resultKey === id) {
    root.querySelector("#connection").textContent = connectionLabel();
    renderRematchControls();
    const replayButton = root.querySelector("#replay-last-move");
    if (replayButton) replayButton.disabled = busy || animating;
    return;
  }
  const winner = state.phase.winner;
  const name = players[winner].name;
  const won = winner === current.you;
  const reason = {
    three_cats: "Three cats in a row",
    eight_cats: "Eight cats on the quilt",
    resignation: "Won by resignation",
  }[state.phase.reason];
  const confetti = Array.from(
    { length: 18 },
    (_, i) =>
      `<i style="--i:${i};--x:${8 + ((i * 29) % 84)}%;--delay:${(i % 4) * 0.06}s"></i>`,
  ).join("");
  root.innerHTML = `<section class="result-card result-screen animate__animated ${won ? "animate__bounceIn" : "animate__fadeIn"}" data-result-key="${escape(id)}">
    <span class="eyebrow">A QUILT WELL PLAYED</span>
    <h1 aria-live="polite">${won ? "You won the quilt!" : `${escape(name)} wins the quilt!`}</h1>
    <p class="result-copy">${won ? "A little victory. A lot of purrs." : "A lovely rivalry. There’s always another quilt."}</p>
    <div class="cat-party" data-winner="${winner}" aria-hidden="true">
      <div class="party-confetti">${confetti}</div>
      <div class="dancer kitten-dancer">${cat("kitten", winner)}</div>
      <div class="dancer champion"><svg class="crown" viewBox="0 0 64 44"><path d="M8 35 4 9l17 12L32 4l11 17L60 9l-4 26Z" fill="#e6bb61" stroke="#956b32" stroke-width="3" stroke-linejoin="round"/><path d="M10 40h44" stroke="#956b32" stroke-width="4" stroke-linecap="round"/></svg>${cat("cat", winner)}</div>
      <div class="dancer kitten-dancer">${cat("kitten", winner)}</div>
    </div>
    <p class="connection" id="connection">${connectionLabel()}</p>
    <div class="winner-chip">${escape(name)} <span>· quilt champion</span></div>
    <p class="result-details"><span class="result-reason">${reason}</span> · ${state.move_count} moves</p>
    <div class="rematch-controls" aria-live="polite"></div>
    <button class="button secondary" id="analyze">Analyze game</button>
    ${replayControls()}
    <div class="result-links"><button class="text-button" id="view-quilt">View final quilt</button><a href="/">Your games</a></div>
  </section>`;
  renderRematchControls();
  bindReplayControls();
  document.querySelector("#view-quilt").addEventListener("click", () => {
    showFinalQuilt = true;
    renderGame();
  });
}

function renderGame() {
  if (!current) return;
  if (animating) {
    lockMoves();
    return;
  }
  const replayFocus =
    replay &&
    ["replay-return", "replay-next"].includes(document.activeElement?.id)
      ? document.activeElement.id
      : null;
  const existing = new Map(
    [...root.querySelectorAll(".piece")].map((node) => [
      Number(node.dataset.piece),
      node,
    ]),
  );
  root.setAttribute("aria-busy", String(busy || animating));
  const shown = displayedSnapshot();
  const { state, players } = shown.game;
  const finished = current.game.state.phase.type === "finished";
  if (finished && !showFinalQuilt && !replay) {
    renderResult();
    return;
  }
  const waiting = players.length < 2;
  const counts = poolCounts(shown, current.you);
  const onQuilt = state.pieces.filter((piece) => piece.pos);
  if (!replay && counts[selectedKind] === 0)
    selectedKind = counts.kitten ? "kitten" : "cat";
  const options =
    !replay && state.phase.type === "graduation" ? state.phase.options : [];
  const singles = new Set(
    options.filter((ids) => ids.length === 1).map((ids) => ids[0]),
  );
  const groups = options
    .map((ids, index) => ({ ids, index }))
    .filter((option) => option.ids.length > 1);
  if (!replay && !groups.some((option) => option.index === selectedOption)) {
    selectedOption = groups[0]?.index ?? -1;
  }
  const selected = options[selectedOption] ?? [];
  const eligible = !busy && !animating && connected && !replay;
  if (eligible && !waiting && !finished) startIdleMotion();
  else stopIdleMotion();
  const yourGraduation =
    !replay &&
    state.phase.type === "graduation" &&
    decisionPlayer(current) === current.you;
  const mixed = [...singles].some((id) => state.pieces[id].kind === "cat");
  const graduationHint = !yourGraduation
    ? "Your partner is choosing which pieces to return."
    : singles.size
      ? mixed
        ? "Your quilt is full. Tap one of your pieces. Kittens become cats; cats return to your pool."
        : "Your quilt is full. Tap a kitten to upgrade it."
      : "Select one group below. The highlighted pieces return to your pool.";
  let squares = "";
  for (let y = 0; y < 6; y++) {
    for (let x = 0; x < 6; x++) {
      const p = state.pieces.find((p) => p.pos?.x === x && p.pos?.y === y);
      const highlighted =
        (p && selected.includes(p.id)) ||
        replay?.highlights?.some((pos) => pos.x === x && pos.y === y);
      const available = eligible && canPlace(current, selectedKind, x, y);
      const upgradeable = eligible && yourGraduation && p && singles.has(p.id);
      const action = upgradeable
        ? ` — ${p.kind === "cat" ? "Return cat" : "Upgrade kitten"}`
        : "";
      squares += `<button class="square ${available ? "available" : ""} ${upgradeable ? "upgradeable" : ""} ${highlighted ? "chosen" : ""}" data-x="${x}" data-y="${y}" ${upgradeable ? `data-upgrade="${p.id}"` : ""} aria-label="${escape(cellLabel(shown, x, y) + action)}" ${available || upgradeable ? "" : "disabled"}></button>`;
    }
  }
  const subtitle = replay
    ? replay.label
    : waiting
      ? "Share the invite below to get started."
      : finished
        ? `Finished in ${state.move_count} moves. Saved to your past games.`
        : state.phase.type === "graduation"
          ? graduationHint
          : `Tap an empty square to place a ${selectedKind}. Moves are final.`;
  root.innerHTML = `<section class="game-page">
    <div class="game-nav">${finished && !replay ? '<button class="text-button" id="celebration-back">← Back to celebration</button>' : '<a href="/">← Your games</a>'}<span class="connection ${connected ? "" : "offline"}" id="connection">${connectionLabel()}</span></div>
    <div class="players">${playerCard(0)}<span class="versus">&amp;</span>${playerCard(1)}</div>
    <div class="game-status" aria-live="polite"><h1>${replay ? `${replay.rows ? "Reviewing" : "Replaying"} move ${replay.recording.steps[0].state.move_count}` : finished ? "The final quilt" : escape(turnMessage(current))}</h1><p ${replay ? 'id="replay-status"' : ""}>${escape(subtitle)}</p></div>
    <div class="motion-viewport"><div class="bed-frame"><div class="quilt"><div class="board" role="group" aria-label="Six by six quilt board">${squares}</div><div class="pieces-layer" aria-hidden="true"></div></div></div></div>
    <div class="board-footnote"><span>A LITTLE NUDGE GOES A LONG WAY</span><span>MOVE ${state.move_count}</span></div>
    ${replayControls()}
    ${finished && !replay ? '<div class="rematch-controls" aria-live="polite"></div>' : ""}
    ${!replay && !waiting && !finished && state.phase.type === "placement" ? `<div class="piece-picker" aria-label="Choose a piece">${["kitten", "cat"].map((kind) => `<button class="pick ${kind === selectedKind ? "selected" : ""}" data-kind="${kind}" aria-pressed="${kind === selectedKind}" ${counts[kind] && eligible && state.turn === current.you ? "" : "disabled"}>${cat(kind, current.you, !onQuilt.length && kind === selectedKind)}<span><strong>${kind === "cat" ? "Cat" : "Kitten"}</strong><small>${counts[kind]} in your pool</small></span></button>`).join("")}</div>` : ""}
    ${waiting ? `<div class="invite-box"><p>Every quilt needs a second cat person.</p><div class="invite-link"><input id="invite-url" aria-label="Invite link" readonly value="${escape(location.origin + "/invite/" + gameId)}"><button class="button" id="copy-invite">Copy link</button></div><p class="small" style="margin:8px 0 0">Send this link to your partner. Keep it just between you.</p></div>` : ""}
    ${
      groups.length && yourGraduation
        ? `<div class="graduation"><p>Pick one group to return to your pool.</p><div class="graduation-options">${groups
            .map(
              ({ ids, index }) =>
                `<button class="option ${index === selectedOption ? "selected" : ""}" data-option="${index}" ${eligible ? "" : "disabled"}>Graduate ${ids
                  .map((id) => {
                    const pos = state.pieces[id].pos;
                    return `${String.fromCharCode(65 + pos.x)}${pos.y + 1}`;
                  })
                  .join(" · ")}</button>`,
            )
            .join(
              "",
            )}</div><button class="button wide" id="graduate" ${eligible ? "" : "disabled"}>Confirm selection →</button></div>`
        : ""
    }
    ${!replay && !waiting && !finished ? '<div class="game-controls"><button class="text-button" id="resign">Resign this game</button><span class="text-button">Saved after every move</span></div>' : ""}
  </section>`;
  if (finished) renderRematchControls();
  bindReplayControls();
  document.querySelector("#celebration-back")?.addEventListener("click", () => {
    showFinalQuilt = false;
    renderGame();
  });
  const layer = document.querySelector(".pieces-layer");
  for (const piece of onQuilt) {
    const node = existing.get(piece.id) ?? pieceNode(piece);
    if (!node.classList.contains(piece.kind)) {
      node.className = `piece ${piece.kind}`;
      node.innerHTML = cat(piece.kind, piece.owner, true);
    }
    position(node, piece.pos);
    node.style.setProperty("--diagonal", piece.pos.x + piece.pos.y);
    layer.append(node);
  }
  document.querySelectorAll(".square.available").forEach((square) =>
    square.addEventListener("click", () => {
      if (!busy && !animating && connected)
        submit({
          type: "place",
          kind: selectedKind,
          x: Number(square.dataset.x),
          y: Number(square.dataset.y),
        });
    }),
  );
  document.querySelectorAll("[data-kind]").forEach((button) =>
    button.addEventListener("click", () => {
      selectedKind = button.dataset.kind;
      renderGame();
    }),
  );
  document
    .querySelectorAll("[data-upgrade]")
    .forEach((square) =>
      square.addEventListener("click", () =>
        submit({ type: "graduate", pieces: [Number(square.dataset.upgrade)] }),
      ),
    );
  document.querySelectorAll("[data-option]").forEach((button) =>
    button.addEventListener("click", () => {
      selectedOption = Number(button.dataset.option);
      renderGame();
    }),
  );
  document
    .querySelector("#graduate")
    ?.addEventListener("click", () =>
      submit({ type: "graduate", pieces: options[selectedOption] }),
    );
  document.querySelector("#copy-invite")?.addEventListener("click", copyInvite);
  document
    .querySelector("#resign")
    ?.addEventListener("click", confirmResignation);
  if (replayFocus)
    root.querySelector(`#${replayFocus}`)?.focus({ preventScroll: true });
}

function pieceNode(piece) {
  const node = document.createElement("div");
  node.className = `piece ${piece.kind}`;
  node.dataset.piece = piece.id;
  node.innerHTML = cat(piece.kind, piece.owner, true);
  return node;
}

function startIdleMotion() {
  // Choosing a piece or highlighting a group redraws the same turn.
  if (idleTimers.length) return;
  idleTimers = [
    [10, "sway"],
    [20, "bounce"],
    [30, "jig"],
    [60, "knead"],
    [66, "sleep"],
  ].map(([seconds, step]) =>
    setTimeout(() => {
      root.dataset.idle = step;
    }, seconds * 1000),
  );
}

function stopIdleMotion() {
  for (const timer of idleTimers) clearTimeout(timer);
  idleTimers = [];
  delete root.dataset.idle;
}

function lockMoves() {
  stopIdleMotion();
  root.setAttribute("aria-busy", String(!replay));
  root
    .querySelectorAll(
      ".square, .pick, .option, #graduate, #resign, #replay-last-move",
    )
    .forEach((node) => {
      node.disabled = true;
    });
}

function stopMotion() {
  stopIdleMotion();
  motionController?.abort();
  replay?.controller.abort();
  replay = null;
  motionController = null;
  animating = false;
}

async function animateEffects(next, signal) {
  const layer = root.querySelector(".pieces-layer");
  if (!layer) return;
  const size = layer.getBoundingClientRect().width / 6;
  const placed = next.effects.find((effect) => effect.motion === "place");
  const frame = (
    offset,
    x,
    y,
    sx = 1,
    sy = 1,
    rotation = 0,
    opacity = 1,
    easing = "ease-in-out",
  ) => ({
    offset,
    transform: `translate(${x * size}px, ${y * size}px) rotate(${rotation}deg) scale(${sx}, ${sy})`,
    opacity,
    easing,
  });
  for (const motion of ["place", "nudge", "graduate"]) {
    if (signal.aborted || !layer.isConnected) return;
    await Promise.all(
      next.effects
        .filter((effect) => effect.motion === motion)
        .map(async (effect) => {
          const piece = next.game.state.pieces[effect.piece];
          let node = layer.querySelector(`[data-piece="${effect.piece}"]`);
          if (!node) {
            node = pieceNode({ ...piece, kind: effect.kind });
            layer.append(node);
          }
          position(node, effect.from ?? effect.to);
          let keyframes;
          let duration;
          if (motion === "place") {
            duration = 650;
            keyframes = [
              frame(0, 0, -1.35, 0.85, 1.1, -12),
              frame(0.42, 0, 0.08, 1.2, 0.78, 0, 1, "ease-out"),
              frame(0.65, 0, -0.38, 0.92, 1.1, 7),
              frame(0.84, 0, 0.02, 1.07, 0.94),
              frame(1, 0, 0),
            ];
          } else if (motion === "nudge") {
            duration = 750;
            const dx = effect.to
              ? effect.to.x - effect.from.x
              : effect.from.x - placed.to.x;
            const dy = effect.to
              ? effect.to.y - effect.from.y
              : effect.from.y - placed.to.y;
            if (effect.to) {
              keyframes = [
                frame(0, 0, 0),
                frame(0.15, -dx * 0.08, -dy * 0.08, 1.12, 0.88),
                frame(0.4, dx * 0.5, dy * 0.5 - 0.38, 0.92, 1.08, dx * 12),
                frame(0.7, dx * 1.1, dy * 1.1, 1.15, 0.85, 0, 1, "ease-out"),
                frame(0.85, dx, dy - 0.12, 0.96, 1.04),
                frame(1, dx, dy),
              ];
            } else {
              const spin = (dx || dy) * 100;
              keyframes = [
                frame(0, 0, 0),
                frame(0.15, -dx * 0.08, -dy * 0.08, 1.12, 0.88),
                frame(0.45, dx * 0.75, dy * 0.75 - 0.28, 1, 1, spin * 0.35),
                frame(0.7, dx * 1.35, dy * 1.35 + 0.12, 0.92, 0.92, spin * 0.7),
                frame(
                  1,
                  dx * 1.7,
                  dy * 1.7 + 0.5,
                  0.65,
                  0.65,
                  spin,
                  0,
                  "ease-in",
                ),
              ];
            }
          } else {
            duration = 600;
            node.className = `piece ${effect.kind}`;
            node.innerHTML = cat(effect.kind, piece.owner);
            const pool = root.querySelector(
              `.player-card.owner-${piece.owner} .player-pool`,
            );
            const rect = pool.getBoundingClientRect();
            const origin = node.getBoundingClientRect();
            const dx =
              (rect.x + rect.width / 2 - origin.x - origin.width / 2) / size;
            const dy =
              (rect.y + rect.height / 2 - origin.y - origin.height / 2) / size;
            keyframes = [
              frame(0, 0, 0),
              frame(0.2, 0, 0.06, 1.15, 0.85),
              frame(0.45, 0, -0.45, 1.18, 1.18, piece.owner ? 12 : -12),
              frame(0.75, dx * 0.55, dy * 0.55 - 0.25, 0.7, 0.7, 0, 0.9),
              frame(1, dx, dy, 0.2, 0.2, 0, 0),
            ];
          }
          const animation = node.animate(keyframes, {
            duration,
            fill: "both",
            easing: "linear",
          });
          const cancel = () => animation.cancel();
          signal.addEventListener("abort", cancel, { once: true });
          try {
            await animation.finished;
            if (effect.to) position(node, effect.to);
            else node.remove();
          } finally {
            signal.removeEventListener("abort", cancel);
            animation.cancel();
          }
        }),
    );
  }
}

function enqueue(next, animate = true) {
  if (replay && next.game.id === gameId && acceptSnapshot(current, next)) {
    stopMotion();
    renderGame();
  }
  const epoch = routeEpoch;
  updates = updates.then(async () => {
    if (
      epoch !== routeEpoch ||
      gameId !== next.game.id ||
      !acceptSnapshot(current, next)
    )
      return;
    const previous = current;
    const sameDecisionPlayer =
      previous && decisionPlayer(previous) === decisionPlayer(next);
    stopIdleMotion();
    current = next;
    if (
      previous &&
      !previous.game.rematch.game_id &&
      next.game.rematch.game_id
    ) {
      history.pushState({}, "", `/game/${next.game.rematch.game_id}`);
      // route() enqueues the next game's snapshot; awaiting it here would
      // deadlock this serial queue. Its epoch guards isolate the old stream.
      route();
      return;
    }
    if (!sameDecisionPlayer) selectedOption = 0;
    const shouldAnimate =
      animate &&
      !reducedMotion.matches &&
      !document.hidden &&
      previous &&
      next.game.revision === previous.game.revision + 1 &&
      next.effects.length;
    if (shouldAnimate) {
      const controller = new AbortController();
      motionController = controller;
      animating = true;
      lockMoves();
      try {
        await animateEffects(next, controller.signal);
      } catch (error) {
        if (!controller.signal.aborted)
          console.error("Piece animation failed", error);
      } finally {
        if (motionController === controller) {
          motionController = null;
          animating = false;
          if (epoch === routeEpoch && gameId === next.game.id) renderGame();
        }
      }
    } else renderGame();
  });
  return updates;
}

async function submit(action, endpoint = "actions") {
  if (busy || animating || replay || !connected || !current) return;
  busy = true;
  const id = gameId;
  const epoch = routeEpoch;
  const revision = current.game.revision;
  if (endpoint === "rematch") renderGame();
  else lockMoves();
  try {
    const next = await api(`/api/games/${id}/${endpoint}`, {
      revision,
      action,
    });
    if (epoch !== routeEpoch || gameId !== id) return;
    await enqueue(next);
  } catch (error) {
    if (epoch !== routeEpoch || gameId !== id) return;
    if (error.current) await enqueue(error.current, false);
    else {
      if (endpoint === "actions") {
        // Give a keepalive POST time to commit. WebKit can discard its
        // response on reload while the server is still applying the action.
        await new Promise((resolve) => setTimeout(resolve, 150));
        if (
          epoch !== routeEpoch ||
          gameId !== id ||
          !canConnect() ||
          current.game.revision !== revision
        )
          return;
      }
      // A response may be lost after a successful commit. Read saved state
      // before restoring controls, including the accepted next-game link.
      try {
        const saved = await api(`/api/games/${id}`);
        if (epoch !== routeEpoch || gameId !== id) return;
        await enqueue(saved, false);
      } catch (readError) {
        if (epoch !== routeEpoch || gameId !== id) return;
        recoverConnection(readError);
      }
    }
    if (epoch === routeEpoch && gameId === id)
      message(
        error.message || "Connection interrupted. Checking your saved game…",
      );
  } finally {
    if (epoch === routeEpoch && gameId === id) {
      busy = false;
      renderGame();
    }
  }
}

function connectionLabel() {
  return {
    connecting: "Connecting…",
    connected: "Connected · game saved",
    reconnecting: "Reconnecting…",
    offline: "Offline · waiting for connection",
    paused: "Paused · return to resume",
    unavailable: "Connection unavailable",
  }[connectionState];
}

function stopConnection() {
  ++connectionEpoch;
  clearTimeout(retryTimer);
  retryTimer = undefined;
  source?.close();
  source = null;
  connected = false;
}

function canConnect() {
  return authorizedView && gameId && !document.hidden && navigator.onLine;
}

function pauseConnection() {
  stopConnection();
  connectionState = navigator.onLine ? "paused" : "offline";
  stopMotion();
  if (current) renderGame();
}

function recoverConnection(error) {
  if (
    error?.status &&
    error.status < 500 &&
    error.status !== 408 &&
    error.status !== 429
  ) {
    renderError(error);
    return;
  }
  stopConnection();
  if (!canConnect()) {
    if (authorizedView) pauseConnection();
    return;
  }
  connectionState = "reconnecting";
  if (current && !animating) renderGame();
  const epoch = routeEpoch;
  const generation = connectionEpoch;
  const id = gameId;
  const delay = [1000, 2000, 4000, 8000, 15000][Math.min(retryStep++, 4)];
  retryTimer = setTimeout(async () => {
    retryTimer = undefined;
    try {
      const snapshot = await api(`/api/games/${id}`);
      if (
        epoch !== routeEpoch ||
        generation !== connectionEpoch ||
        !canConnect()
      )
        return;
      await enqueue(snapshot, false);
      if (
        epoch !== routeEpoch ||
        generation !== connectionEpoch ||
        !canConnect()
      )
        return;
      connect();
    } catch (readError) {
      if (epoch === routeEpoch && generation === connectionEpoch)
        recoverConnection(readError);
    }
  }, delay);
}

function connect() {
  stopConnection();
  if (!canConnect()) {
    if (authorizedView) pauseConnection();
    return;
  }
  const id = gameId;
  const epoch = routeEpoch;
  const stream = new EventSource(`/api/games/${id}/events`);
  source = stream;
  let initial = true;
  stream.addEventListener("snapshot", (event) => {
    if (gameId !== id || epoch !== routeEpoch || source !== stream) return;
    let snapshot;
    try {
      snapshot = JSON.parse(event.data);
      if (snapshot.game.id !== id || snapshot.you !== current.you)
        throw new Error("Invalid game snapshot");
    } catch (error) {
      recoverConnection(error);
      return;
    }
    connected = true;
    connectionState = "connected";
    retryStep = 0;
    const first = initial;
    initial = false;
    enqueue(snapshot, !first).then(() => {
      if (
        !busy &&
        !animating &&
        gameId === id &&
        epoch === routeEpoch &&
        source === stream
      )
        renderGame();
    });
  });
  stream.onerror = () => {
    if (gameId === id && epoch === routeEpoch && source === stream)
      recoverConnection();
  };
}

async function copyInvite() {
  const input = document.querySelector("#invite-url");
  try {
    if (!navigator.clipboard) throw new Error("Manual copy needed");
    await navigator.clipboard.writeText(input.value);
    message("Invite copied. Send it to your person.");
  } catch {
    if (!input.isConnected) return;
    input.focus({ preventScroll: true });
    input.select();
    input.setSelectionRange(0, input.value.length);
    let copied = false;
    try {
      // Local HTTP lacks the secure Clipboard API. This command still works
      // during the tap in browsers that support the legacy copy operation.
      copied = document.execCommand("copy");
    } catch {
      // Leave the entire link selected when the browser refuses both paths.
    }
    message(
      copied
        ? "Invite copied. Send it to your person."
        : "Your browser blocked copying. Link selected — touch and hold to copy.",
    );
  }
}

function confirmResignation() {
  if (busy || animating || replay || !connected) return;
  const dialog = document.createElement("dialog");
  dialog.setAttribute("aria-labelledby", "resign-title");
  dialog.innerHTML =
    '<h2 id="resign-title">Leave this quilt?</h2><p class="small">Your partner will win this game. You can always start another.</p><div class="dialog-actions"><button class="button secondary" id="keep-playing">Keep playing</button><button class="button" id="confirm-resign">Resign</button></div>';
  document.body.append(dialog);
  dialog.addEventListener("close", () => dialog.remove());
  dialog
    .querySelector("#keep-playing")
    .addEventListener("click", () => dialog.close());
  dialog.querySelector("#confirm-resign").addEventListener("click", () => {
    dialog.close();
    submit({ type: "resign" });
  });
  dialog.showModal();
}

async function route() {
  const epoch = ++routeEpoch;
  stopMotion();
  stopConnection();
  authorizedView = false;
  connectionState = "connecting";
  retryStep = 0;
  current = null;
  busy = false;
  animating = false;
  showFinalQuilt = false;
  selectedOption = 0;
  selectedKind = "kitten";
  const match = location.pathname.match(/^\/(game|invite)\/([a-zA-Z0-9-]+)$/);
  gameId = match?.[2] ?? null;
  const id = gameId;
  root.setAttribute("aria-busy", "true");
  root.innerHTML = '<p class="loading">Fluffing the pillows…</p>';
  try {
    if (!id) {
      await loadProfile();
      if (epoch === routeEpoch) renderHome();
      return;
    }
    let snapshot;
    try {
      snapshot = await api(`/api/games/${id}`);
    } catch (error) {
      if (epoch !== routeEpoch) return;
      if (
        match[1] === "invite" &&
        ["session_missing", "not_a_member"].includes(error.code)
      ) {
        const status = await api(`/api/games/${id}/invite`);
        if (epoch !== routeEpoch) return;
        if (!status.joinable) {
          renderError({ status: 409, message: "Both seats are taken." });
          return;
        }
        await loadProfile();
        if (epoch === routeEpoch) renderJoin();
        return;
      }
      throw error;
    }
    if (epoch !== routeEpoch) return;
    if (verification?.id === id) {
      const profile = await api("/api/me");
      if (epoch !== routeEpoch) return;
      if (
        profile.player.id !== verification.player ||
        snapshot.you !== verification.you ||
        snapshot.game.players[snapshot.you].id !== verification.player
      ) {
        throw Object.assign(
          new Error("This browser could not retain your game session."),
          { code: "session_invalid" },
        );
      }
      me = profile;
      verification = null;
    }
    if (match[1] === "invite") history.replaceState({}, "", `/game/${id}`);
    authorizedView = true;
    await enqueue(snapshot, false);
    if (epoch === routeEpoch && gameId === id) connect();
  } catch (error) {
    if (epoch === routeEpoch && gameId === id) renderError(error);
  }
}

function setupRules() {
  const dialog = document.querySelector("#rules-dialog");
  const pose = (offset, x, y, extra = {}) => ({ offset, x, y, ...extra });
  const piece = (name, kind, owner, frames, grows = false) => ({
    name,
    kind,
    owner,
    frames,
    grows,
  });
  const landing = (x, y) => [
    pose(0, x, y - 1.5, { opacity: 0, scale: 0.65 }),
    pose(0.05, x, y - 1, { opacity: 1 }),
    pose(0.12, x, y + 0.05, { scale: 1.08 }),
    pose(0.17, x, y - 0.16),
    pose(0.2, x, y),
    pose(1, x, y),
  ];
  const nudge = (x, y, dx, dy) => [
    pose(0, x, y),
    pose(0.2, x, y),
    pose(0.36, x + dx, y + dy - 0.2, { rotation: dx * 8 }),
    pose(0.43, x + dx, y + dy + 0.03),
    pose(0.5, x + dx, y + dy),
    pose(1, x + dx, y + dy),
  ];
  const line = (kind) => [
    piece("placed", kind, 0, landing(3, 4)),
    ...[1, 2, 3].map((x, index) => {
      const frames =
        x === 3
          ? nudge(3, 3, 0, -1).slice(0, -1)
          : [pose(0, x, 2), pose(0.5, x, 2)];
      if (kind === "kitten")
        frames.push(
          pose(0.62, x, 1.85, { scale: 1.1 }),
          pose(0.85, x + 0.5, 7.2),
          pose(1, x + 0.5, 7.2),
        );
      else
        frames.push(
          pose(0.68, x, 1.78, { rotation: index % 2 ? -8 : 8 }),
          pose(0.82, x, 2),
          pose(1, x, 2),
        );
      return piece(
        ["first", "second", "third"][index],
        kind,
        0,
        frames,
        kind === "kitten",
      );
    }),
  ];
  const examples = {
    place: {
      pieces: [piece("placed", "kitten", 0, landing(2, 2))],
      paths: ["M 250 130 V 205"],
    },
    nudge: {
      pieces: [
        piece("placed", "kitten", 0, landing(1, 1)),
        piece("down", "kitten", 0, nudge(1, 2, 0, 1)),
        piece("diagonal", "kitten", 1, nudge(2, 2, 1, 1)),
        piece("edge", "kitten", 1, [
          pose(0, 0, 1),
          pose(0.2, 0, 1),
          pose(0.4, -1, 1, { rotation: -20 }),
          pose(0.5, -1, 1.5, { rotation: -30, opacity: 0.3 }),
          pose(0.78, 1.5, 7.2),
          pose(1, 1.5, 7.2),
        ]),
      ],
      paths: [
        "M 150 275 V 315",
        "M 278 278 L 322 322",
        "M 40 150 H -25 Q -40 620 200 650",
      ],
      pool: "BACK IN THEIR POOL",
    },
    grow: {
      pieces: line("kitten"),
      accent: "M 100 205 H 400 V 295 H 100 Z",
      paths: ["M 350 325 V 285", "M 150 295 H 350 Q 475 490 350 650"],
      pool: "YOUR GROWN-UP CATS",
    },
    grown: {
      pieces: [
        piece("placed", "kitten", 0, landing(1, 1)),
        piece("standing", "cat", 1, [pose(0, 2, 1), pose(1, 2, 1)]),
        piece("adult-placed", "cat", 1, [
          pose(0, 1, 2.5, { opacity: 0 }),
          pose(0.5, 1, 2.5, { opacity: 0, scale: 0.65 }),
          pose(0.55, 1, 3, { opacity: 1 }),
          pose(0.62, 1, 4.05, { scale: 1.08 }),
          pose(0.67, 1, 3.84),
          pose(0.7, 1, 4),
          pose(1, 1, 4),
        ]),
        piece("kitten-neighbor", "kitten", 1, [
          pose(0, 1, 3),
          pose(0.7, 1, 3),
          pose(0.82, 1, 1.8),
          pose(0.9, 1, 2),
          pose(1, 1, 2),
        ]),
        piece("adult-neighbor", "cat", 0, [
          pose(0, 2, 4),
          pose(0.7, 2, 4),
          pose(0.82, 3, 3.8, { rotation: 8 }),
          pose(0.9, 3, 4),
          pose(1, 3, 4),
        ]),
      ],
      accent: "M 202 132 L 216 168 M 216 132 L 202 168",
      paths: ["M 150 325 V 285", "M 275 450 H 315"],
    },
    win: {
      pieces: line("cat"),
      accent: "M 125 295 H 375",
      paths: ["M 350 325 V 285"],
    },
  };
  const demos = [...dialog.querySelectorAll(".rules-demo")].map((figure) => {
    const example = examples[figure.dataset.demo];
    const stage = figure.querySelector(".rules-demo-stage");
    stage.classList.toggle("rules-demo-has-pool", Boolean(example.pool));
    stage.innerHTML = `<div class="rules-demo-quilt" aria-hidden="true">${Array.from({ length: 36 }, (_, i) => `<span class="rules-demo-cell" data-column="${i % 6}" data-row="${Math.floor(i / 6)}"></span>`).join("")}</div>
      <svg class="rules-demo-arrows" viewBox="0 0 600 780" aria-hidden="true"><defs><marker id="rules-arrow-${figure.dataset.demo}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4" markerHeight="4" orient="auto"><path d="M 1 1 L 8 5 L 1 9"/></marker></defs>${example.accent ? `<path d="${example.accent}"/>` : ""}${example.paths.map((d) => `<path d="${d}" stroke-dasharray="9 7" marker-end="url(#rules-arrow-${figure.dataset.demo})"/>`).join("")}</svg>
      ${example.pool ? `<span class="rules-demo-pool" aria-hidden="true">${example.pool}</span>` : ""}`;
    const actors = example.pieces.map((actor) => {
      const final = actor.frames.at(-1);
      const node = document.createElement("span");
      node.className = "rules-demo-piece";
      node.dataset.rulesPiece = actor.name;
      node.setAttribute("aria-hidden", "true");
      node.style.left = `${(final.x * 100) / 6}%`;
      node.style.top = `${(final.y * 100) / 6}%`;
      node.innerHTML = actor.grows
        ? `<img class="rules-demo-image rules-demo-kitten" src="/cat.svg" alt="" draggable="false" data-owner="${actor.owner}"><img class="rules-demo-image" src="/adult.svg" alt="" draggable="false" data-owner="${actor.owner}">`
        : `<img class="rules-demo-image" src="/${actor.kind === "cat" ? "adult" : "cat"}.svg" alt="" draggable="false" data-owner="${actor.owner}">`;
      stage.append(node);
      return { ...actor, node, final };
    });
    return {
      stage,
      actors,
      button: figure.querySelector(".rules-replay"),
      animations: new Set(),
      played: false,
    };
  });
  function stopDemo(demo) {
    for (const animation of demo.animations) animation.cancel();
    demo.animations.clear();
    demo.button.disabled = false;
  }
  function playDemo(demo) {
    if (!dialog.open || document.hidden || reducedMotion.matches) return;
    stopDemo(demo);
    demo.played = true;
    demo.button.disabled = true;
    const animate = (node, frames) => {
      const animation = node.animate(frames, {
        duration: 3600,
        easing: "ease-in-out",
      });
      demo.animations.add(animation);
      animation.onfinish = animation.oncancel = () => {
        demo.animations.delete(animation);
        if (!demo.animations.size) demo.button.disabled = false;
      };
    };
    for (const actor of demo.actors) {
      animate(
        actor.node,
        actor.frames.map((frame) => ({
          offset: frame.offset,
          opacity: frame.opacity ?? 1,
          transform: `translate(${(frame.x - actor.final.x) * 100}%, ${(frame.y - actor.final.y) * 100}%) rotate(${frame.rotation ?? 0}deg) scale(${frame.scale ?? 1})`,
        })),
      );
      if (actor.grows) {
        for (const [index, img] of [
          ...actor.node.querySelectorAll("img"),
        ].entries()) {
          animate(img, [
            { offset: 0, opacity: 1 - index },
            { offset: 0.58, opacity: 1 - index },
            { offset: 0.66, opacity: index },
            { offset: 1, opacity: index },
          ]);
        }
      }
    }
  }
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const demo = demos.find((item) => item.stage === entry.target);
        if (entry.intersectionRatio >= 0.5) {
          if (!demo.played) playDemo(demo);
        } else stopDemo(demo);
      }
    },
    { root: dialog, threshold: 0.5 },
  );
  for (const demo of demos)
    demo.button.addEventListener("click", () => playDemo(demo));
  document.querySelector("#rules-open").addEventListener("click", () => {
    dialog.showModal();
    dialog.scrollTop = 0;
    for (const demo of demos) {
      demo.played = false;
      observer.observe(demo.stage);
    }
  });
  for (const id of ["rules-close", "rules-done"]) {
    document.getElementById(id).addEventListener("click", () => dialog.close());
  }
  dialog.addEventListener("close", () => {
    observer.disconnect();
    demos.forEach(stopDemo);
    document.querySelector("#rules-open").focus({ preventScroll: true });
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) demos.forEach(stopDemo);
  });
  reducedMotion.addEventListener("change", () => {
    if (reducedMotion.matches) demos.forEach(stopDemo);
  });
}
setupRules();
document.addEventListener("click", (event) => {
  const link = event.target.closest("a[href]");
  if (
    !link ||
    event.ctrlKey ||
    event.metaKey ||
    event.shiftKey ||
    event.altKey ||
    event.button !== 0
  )
    return;
  const url = new URL(link.href);
  if (
    url.origin === location.origin &&
    (url.pathname === "/" || /^\/(game|invite)\//.test(url.pathname))
  ) {
    event.preventDefault();
    history.pushState({}, "", url.pathname);
    route();
  }
});
window.addEventListener("popstate", route);
function resumeConnection() {
  if (!authorizedView) return;
  if (canConnect()) recoverConnection();
  else pauseConnection();
}
document.addEventListener("visibilitychange", resumeConnection);
window.addEventListener("online", resumeConnection);
window.addEventListener("offline", resumeConnection);

route();

reducedMotion.addEventListener("change", () => {
  if (animating || replay) {
    stopMotion();
    renderGame();
  }
});
window.addEventListener("resize", () => {
  if (replay?.rows && !animating) return;
  if (animating || replay) {
    stopMotion();
    renderGame();
  }
});
