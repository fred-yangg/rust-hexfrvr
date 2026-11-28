// Paste this entire file into the hex.frvr.com game frame in DevTools.
(() => {
  "use strict";

  // Playwright serializes this function into the live game iframe.
  function readOrPlay(move) {
    const { boardTiles, locs: hand } = window;
    if (!Array.isArray(boardTiles) || boardTiles.length !== 9 || hand?.length !== 3) {
      throw new Error('Hex has not exposed the expected board and three-piece hand.');
    }
    if (boardTiles.some((row, i) => row.length !== 9 - Math.abs(4 - i))) {
      throw new Error('Unsupported Hex board layout.');
    }
    const cells = boardTiles.flat();
    let bits = 0n;
    for (const [i, tile] of cells.entries()) {
      if (typeof tile.used !== 'boolean') throw new Error('Unrecognized Hex cell.');
      if (tile.used) bits |= 1n << BigInt(i);
    }
    const board = bits.toString(16);
    const shapes = hand.map(piece => {
      const offsets = [];
      for (const [row, values] of piece.tiles.entries()) {
        for (const [col, value] of values.entries()) {
          if (value === 1) offsets.push([row, col + Math.floor(row / 2)]);
        }
      }
      const left = Math.min(...offsets.map(([, col]) => col));
      let mask = 0;
      for (const [row, col] of offsets) {
        if (row >= 4 || col - left >= 4) throw new Error('Unrecognized Hex piece.');
        mask |= 1 << (4 * row + col - left);
      }
      return mask.toString(16);
    });
    let tutorial = [];
    if (window.SaveData?.store && !window.SaveData.store.completedTutorial) {
      // These are the two fixed onboarding puzzles in Hex. Rejoining any other
      // position goes directly to the solver, even with incomplete FTUE flags.
      if (board === 'ce02010080867b' && shapes.join(' ') === '231 431 8421') tutorial = [1, 46];
      if (board === '80242010080867b' && shapes[0] === '231' && shapes[1] === '8421') tutorial = [0, 2];
    }
    const state = { board, shapes, tutorial };
    if (!move) return state;
    if (board !== move.board || shapes.join(' ') !== move.shapes.join(' ')) return { changed: true };
    if (window.Modal?.isShowing || (window.Sidebar?.status && window.Sidebar.status !== 'hidden')) {
      return { blocked: 'game dialog or menu' };
    }
    const canvas = document.querySelector('#gameCanvas');
    const rect = canvas.getBoundingClientRect();
    if (document.hidden || window.XS?.isFrozen?.() ||
        document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2) !== canvas) {
      return { blocked: 'game paused or covered' };
    }
    const piece = hand[move.slot];
    const tile = cells[move.anchor];
    const tray = piece.container.parent;
    const pitchX = boardTiles[0][1].x - boardTiles[0][0].x;
    // At full drag scale, the first piece tile is one pitch from its origin,
    // plus the leading empty cells in its top row. Hex offsets the mouse from
    // that origin by the width and height of the tray piece.
    const firstCol = piece.tiles[0].indexOf(1);
    const dest = window.stage.toGlobal({
      x: (tile.parent.x + tile.x - (firstCol + 1) * pitchX + tray.x + piece.tw) * piece.container.scale.x,
      y: (tile.parent.y + tile.y - boardTiles[0][0].y + tray.y + piece.th) * piece.container.scale.x,
    });
    // After the second forced drop, Hex unlocks the tray in a delayed
    // animation. Starting free play earlier can leave the other pieces dim.
    const steps = window.SaveData?.store?.ftueSteps?.split(',');
    const revealingTray = !window.SaveData?.store?.completedTutorial && steps?.[4] === '1' && steps[6] !== '1';
    if (!piece.container.worldVisible || (tutorial.length && piece.container.alpha < 0.9) ||
        (revealingTray && !tutorial.length && hand.some(p => p.container.alpha < 0.9))) {
      return { blocked: 'tray animation' };
    }
    // Address the selected tray object directly. Hit-testing a sliding hand
    // between animation frames can pick the adjacent piece or a power-up.
    // The game handles pickup, snapping, line clears, scoring, and redealing.
    function pointer(global) {
      return { isMouseEvent: true, event: { global, getLocalPosition: node => node.toLocal(global) } };
    }
    piece.container.emit('down', pointer(piece.wiggleContainer.toGlobal({ x: 0, y: 0 })));
    const drop = pointer(dest);
    try { window.stage.emit('move', drop); }
    finally { window.stage.emit('up', drop); }
    return { sent: true };
  }

  function createSolver() {
    const positions = [];
    const index = Array.from({ length: 9 }, () => []);
    const lines = Array(27).fill(0n);
    const edgeStarts = new Map();
    let edgeCount = 0;
    for (let row = 0; row < 9; row++) {
      for (let col = Math.max(0, row - 4); col <= Math.min(8, row + 4); col++) {
        const i = positions.length;
        index[row][col] = i;
        positions.push([row, col]);
        const bit = 1n << BigInt(i);
        lines[row] |= bit;
        lines[9 + col] |= bit;
        lines[18 + (col - row + 4)] |= bit;
      }
    }

    // Group adjacent pairs by bit distance. Each set bit marks the first
    // cell of an edge, so padding and row boundaries never add false pairs.
    for (const [i, [row, col]] of positions.entries()) {
      for (const [dr, dc] of [[0, 1], [1, 0], [1, 1]]) {
        const j = index[row + dr]?.[col + dc];
        if (j === undefined) continue;
        const shift = j - i;
        edgeStarts.set(shift, (edgeStarts.get(shift) ?? 0n) | (1n << BigInt(i)));
        edgeCount++;
      }
    }
    const weights = [1, edgeCount + 1, (edgeCount + 1) ** 2];
    const halves = bits => [Number(BigInt.asIntN(32, bits)), Number(bits >> 32n)];
    const edges = Array.from(edgeStarts, ([shift, mask]) => [shift, ...halves(mask)]);
    const cache = new Map();

    function placements(shape) {
      if (cache.has(shape)) return cache.get(shape);
      const mask = parseInt(shape, 16);
      if (!Number.isInteger(mask) || mask <= 0 || mask > 0xffff) throw new Error('Invalid piece shape');
      const offsets = [];
      for (let bit = 0; bit < 16; bit++) {
        if (mask & (1 << bit)) offsets.push([bit >> 2, bit % 4]);
      }
      const [firstRow, firstCol] = offsets[0];
      const options = [];
      for (const [anchor, [row, col]] of positions.entries()) {
        const cells = offsets.map(([r, c]) => index[row + r - firstRow]?.[col + c - firstCol]);
        if (cells.some(i => i === undefined)) continue;
        const bits = cells.reduce((acc, i) => acc | (1n << BigInt(i)), 0n);
        const [lo, hi] = halves(bits);
        const checks = lines.filter(line => (line & bits) !== 0n).map(halves);
        options.push({ anchor, lo, hi, checks });
      }
      cache.set(shape, options);
      return options;
    }

    function popcount(n) {
      n -= (n >>> 1) & 0x55555555;
      n = (n & 0x33333333) + ((n >>> 2) & 0x33333333);
      return Math.imul((n + (n >>> 4)) & 0x0f0f0f0f, 0x01010101) >>> 24;
    }

    function cohesion(lo, hi) {
      const emptyLo = ~lo, emptyHi = ~hi;
      let count = 0;
      for (const [shift, startsLo, startsHi] of edges) {
        const neighborLo = (emptyLo >>> shift) | (emptyHi << (32 - shift));
        count += popcount(emptyLo & neighborLo & startsLo);
        count += popcount(emptyHi & (emptyHi >>> shift) & startsHi);
      }
      return count;
    }

    function forecast(lo, hi, piece) {
      lo |= piece.lo;
      hi |= piece.hi;
      let clearLo = 0, clearHi = 0;
      for (const [lineLo, lineHi] of piece.checks) {
        if ((lo & lineLo) === lineLo && (hi & lineHi) === lineHi) {
          clearLo |= lineLo;
          clearHi |= lineHi;
        }
      }
      return [lo & ~clearLo, hi & ~clearHi];
    }

    return function chooseMove({ board, shapes, tutorial }) {
      const [boardLo, boardHi] = halves(BigInt('0x' + board));
      const hand = shapes.map(placements);
      // Identical pieces have the same continuations. Explore them in tray
      // order so the search can still use both copies at successive plies.
      const earlierCopies = shapes.map((shape, slot) => {
        let mask = 0;
        for (let i = 0; i < slot; i++) if (shapes[i] === shape) mask |= 1 << i;
        return mask;
      });
      let bestDepth = 0, bestScore = -1, bestSlot, bestPiece;

      function visit(lo, hi, used, ply, score, firstSlot, firstPiece) {
        for (let slot = 0; slot < hand.length; slot++) {
          if ((used & (1 << slot)) || (earlierCopies[slot] & ~used)) continue;
          for (const piece of hand[slot]) {
            if ((lo & piece.lo) || (hi & piece.hi)) continue;
            const [nextLo, nextHi] = forecast(lo, hi, piece);
            const rank = score + weights[ply] * cohesion(nextLo, nextHi);
            const depth = ply + 1;
            if (depth > bestDepth || (depth === bestDepth && rank > bestScore)) {
              bestDepth = depth;
              bestScore = rank;
              bestSlot = firstSlot ?? slot;
              bestPiece = firstPiece ?? piece;
            }
            if (depth < 3) {
              visit(nextLo, nextHi, used | (1 << slot), depth, rank, firstSlot ?? slot, firstPiece ?? piece);
            }
          }
        }
      }

      if (tutorial.length) {
        bestSlot = tutorial[0];
        bestPiece = hand[bestSlot].find(p => p.anchor === tutorial[1]);
        if (!bestPiece || (bestPiece.lo & boardLo) || (bestPiece.hi & boardHi)) {
          throw new Error('Tutorial placement does not fit the observed board');
        }
      } else {
        visit(boardLo, boardHi, 0, 0, 0, undefined, undefined);
      }
      if (!bestPiece) return null;
      const [lo, hi] = forecast(boardLo, boardHi, bestPiece);
      const expected = ((BigInt(hi) << 32n) | BigInt(lo >>> 0)).toString(16);
      return { slot: bestSlot, anchor: bestPiece.anchor, expected, depth: bestDepth };
    };
  }

  // The command-line player imports the same adapter via Node. A console
  // paste runs the browser branch and requires no module loader.
  if (typeof window === 'undefined' && typeof module !== 'undefined') {
    module.exports = { readOrPlay, createSolver };
    return;
  }
  if (location.hostname !== 'hex.frvr.com') {
    console.info('Choose hex.frvr.com in the DevTools frame selector, then paste the script there. The board lives inside that frame.');
    return;
  }
  if (window.hexBot?.running) {
    console.info('Hex player is already running. Use hexBot.stop() to stop it.');
    return;
  }

  let running = true, moves = 0;
  const control = {
    get running() { return running; },
    get moves() { return moves; },
    stop() { running = false; },
  };
  window.hexBot = control;
  const active = () => running && window.hexBot === control;
  const wait = ms => new Promise(resolve => setTimeout(resolve, ms));

  async function play() {
    const readyBy = performance.now() + 90000;
    while (!window.boardTiles?.length || window.locs?.length !== 3) {
      if (!active()) return;
      if (performance.now() > readyBy) throw new Error('The Hex board did not load in 90 seconds');
      await wait(100);
    }
    const chooseMove = createSolver();
    const started = performance.now();
    while (active()) {
      const state = readOrPlay();
      const move = chooseMove(state);
      if (!move) { console.info('Hex player finished. No legal moves remain.'); return; }
      const attemptedAt = performance.now();
      let announced = false;
      while (active()) {
        const result = readOrPlay({ ...state, ...move });
        if (result.changed) break;
        if (result.sent) {
          const observed = readOrPlay();
          if (observed.board === move.expected) {
            moves++;
            if (moves % 25 === 0) {
              const rate = moves * 1000 / (performance.now() - started);
              console.info(`Hex player: ${moves} verified moves (${rate.toFixed(1)} moves/s).`);
            }
            break;
          }
          if (observed.board !== state.board || observed.shapes.join() !== state.shapes.join()) {
            throw new Error(`Unexpected board after drop: expected ${move.expected}, observed ${observed.board}`);
          }
        }
        const elapsed = performance.now() - attemptedAt;
        const reason = result.blocked || 'Game did not accept the move';
        if (elapsed > 90000) throw new Error(reason);
        if (elapsed > 2000 && !announced) {
          console.info(`Hex player waiting (${reason}). Keep the board visible and dismiss any game dialog.`);
          announced = true;
        }
        await wait(announced ? 100 : 25);
      }
      // Let the game process timers and let DevTools process stop().
      await wait(0);
    }
  }
  console.info('Hex player started. Use hexBot.stop() to stop it and hexBot.moves to see verified placements.');
  play().catch(error => console.error('Hex player stopped.', error)).finally(() => { running = false; });
})();
