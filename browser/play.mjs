import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { chromium } from 'playwright';
import { readOrPlay } from './scene.mjs';

const gameUrl = 'https://frvr.com/play/hex/';
const root = fileURLToPath(new URL('../', import.meta.url));
const args = parseArgs({ options: {
  cdp: { type: 'string' },
  profile: { type: 'string' },
  headless: { type: 'boolean' },
  moves: { type: 'string' },
  help: { type: 'boolean', short: 'h' },
} }).values;
if (args.help) {
  console.log(`npm run play -- [--moves N] [--headless] [--profile DIR | --cdp URL]
Launch a Chromium window, or attach to an open Hex tab via remote debugging.
Play until game over or the move limit. Press Ctrl+C to stop.`);
  process.exit(0);
}
const limit = args.moves === undefined ? Infinity : Number(args.moves);
if (args.moves !== undefined && (!Number.isSafeInteger(limit) || limit < 1)) {
  throw new Error('--moves must be a positive integer');
}
if (args.cdp && (args.profile || args.headless)) throw new Error('--cdp uses the existing browser profile and window');

function isGamePage(page) {
  const url = new URL(page.url());
  return url.origin === 'https://frvr.com' && url.pathname.replace(/\/$/, '') === '/play/hex';
}

async function placeMove(iframe, frame, move, expected) {
  const start = performance.now();
  let announced = false;
  let reason = 'game did not accept the drag';
  while (performance.now() - start < 90000) {
    const visible = await iframe.evaluate(el => {
      const r = el.getBoundingClientRect();
      return document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) === el;
    });
    const result = visible ? await frame.evaluate(readOrPlay, move) : { blocked: 'game window covered' };
    if (result.changed) return { state: await frame.evaluate(readOrPlay), accepted: false };
    if (result.blocked) {
      reason = result.blocked;
    } else {
      const state = await frame.evaluate(readOrPlay);
      if (state.board === expected) return { state, accepted: true };
      if (state.board !== move.board || state.shapes.join() !== move.shapes.join()) {
        throw new Error(`Unexpected result for slot ${move.slot + 1}, cell ${move.anchor}. Expected board ${expected}, observed ${state.board}.`);
      }
      reason = 'game did not accept the drag';
    }
    if (performance.now() - start > 2000 && !announced) {
      console.log(`Waiting for play to resume (${reason}).`);
      announced = true;
    }
    await delay(announced ? 150 : 25);
  }
  throw new Error(`No move accepted for 90 seconds (${reason}). Check the game window.`);
}

async function openBoard(page) {
  await page.bringToFront();
  const iframe = page.locator('iframe#game-frame');
  const canvas = iframe.contentFrame().locator('canvas#gameCanvas');
  console.log('Waiting for the Hex board…');
  await canvas.waitFor({ state: 'visible', timeout: 90000 });
  const frame = await (await iframe.elementHandle()).contentFrame();
  if (!frame || new URL(frame.url()).origin !== 'https://hex.frvr.com') throw new Error('Unexpected game iframe');
  await frame.waitForFunction(() => window.boardTiles?.length === 9 && window.locs?.length === 3,
    undefined, { timeout: 90000 });
  await canvas.scrollIntoViewIfNeeded();
  return { frame, iframe };
}

async function play({ frame, iframe }, solver) {
  const replies = createInterface({ input: solver.stdout })[Symbol.asyncIterator]();
  const start = performance.now();
  let count = 0;
  let state = await frame.evaluate(readOrPlay);
  while (count < limit) {
    const request = [state.board, ...state.shapes, ...state.tutorial].join(' ');
    if (solver.stdin.destroyed) throw new Error('Rust solver input closed');
    solver.stdin.write(request + '\n');
    const { value, done } = await replies.next();
    if (done) throw new Error('Rust solver exited before returning a move');
    if (value === 'over') { console.log('Game over. No legal placement remains.'); break; }
    if (value.startsWith('error ')) throw new Error(value);
    const [slot, anchor, expected, depth] = value.split(' ');
    const move = { ...state, slot: Number(slot), anchor: Number(anchor) };
    const result = await placeMove(iframe, frame, move, expected);
    state = result.state;
    if (!result.accepted) continue;
    count++;
    if (depth === '0') console.log(`Tutorial placement ${count} accepted.`);
    if (count % 25 === 0) console.log(`${count} verified moves (${rate()} moves/s)`);
  }
  console.log(`Finished with ${count} verified moves (${rate()} moves/s).`);
  function rate() { return (count * 1000 / (performance.now() - start)).toFixed(2); }
}

let context, attached, solver;
let stopping = false;
async function cleanUp() {
  if (solver && !solver.stdin.destroyed && !solver.stdin.writableEnded) solver.stdin.end();
  // Closing a connectOverCDP connection disconnects Playwright. The external
  // browser and its tabs remain available to their owner.
  if (attached) await attached.close();
  else await context?.close();
}
process.once('SIGINT', () => {
  stopping = true;
  process.exitCode = 130;
  void cleanUp();
});
try {
  let page;
  if (args.cdp) {
    attached = await chromium.connectOverCDP(args.cdp);
    if (stopping) throw new Error('Interrupted');
    const matches = attached.contexts().flatMap(c => c.pages()).filter(isGamePage);
    if (matches.length !== 1) throw new Error(`Expected one open Hex FRVR tab, found ${matches.length}.`);
    [page] = matches;
  } else {
    const profile = args.profile ?? fileURLToPath(new URL('../target/hex-browser-profile/', import.meta.url));
    context = await chromium.launchPersistentContext(profile, {
      headless: args.headless ?? false, handleSIGINT: false, viewport: { width: 1280, height: 900 },
    });
    if (stopping) throw new Error('Interrupted');
    page = context.pages()[0] ?? await context.newPage();
    await page.goto(gameUrl, { waitUntil: 'domcontentloaded', timeout: 90000 });
  }
  if (stopping) throw new Error('Interrupted');
  const board = await openBoard(page);
  if (stopping) throw new Error('Interrupted');
  solver = spawn('cargo', ['run', '--quiet', '--locked', '--release', '--', '--browser-solver'], {
    cwd: root, stdio: ['pipe', 'pipe', 'inherit'],
  });
  // A broken input pipe also closes stdout. The request loop reports the
  // missing reply, including when Cargo exits on a failed build.
  solver.stdin.on('error', () => {});
  await once(solver, 'spawn');
  await play(board, solver);
} catch (error) {
  if (!stopping) { console.error(error.message); process.exitCode = 1; }
} finally {
  await cleanUp();
}
