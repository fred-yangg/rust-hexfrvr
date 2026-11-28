// Open Hex FRVR, choose hex.frvr.com in the DevTools Console frame selector,
// and paste this file. hexBot.stop() stops play. Paste again to resume.
// hexBot.clearSpeed sets the multi-line animation speed (50 by default, 1 for normal).
(() => {
  "use strict";

  function readState() {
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
    return { board, shapes, tutorial };
  }

  // A combo schedules one score callback per cleared line, staggered by
  // 300 ms, plus a final bonus for 3+ lines. The last callback unlocks input.
  // Keep the callbacks and their order. Only compress a matching sequence
  // registered synchronously by this drop; other game timers run normally.
  function releasePiece(pointer, lines) {
    const release = () => window.stage.emit('up', pointer);
    const speed = control.clearSpeed;
    const engine = window.XS;
    if (lines < 2 || !Number.isFinite(speed) || speed <= 1 || typeof engine?.setTimeout !== 'function') {
      return release();
    }
    const schedule = engine.setTimeout;
    let lineCallback, scheduled = 0;
    engine.setTimeout = function (callback, ms, ...args) {
      if (ms === 0 && typeof callback === 'function') {
        lineCallback = Function.prototype.toString.call(callback);
        scheduled = 1;
      } else if (scheduled > 0 && scheduled < lines && ms === 300 * scheduled &&
                 typeof callback === 'function' && Function.prototype.toString.call(callback) === lineCallback) {
        scheduled++;
        ms /= speed;
      } else {
        // The combo bonus is queued immediately after the last line.
        if (lines >= 3 && scheduled === lines && ms === 300 * (lines + 1)) ms /= speed;
        scheduled = 0;
      }
      return schedule.call(this, callback, ms, ...args);
    };
    try { return release(); }
    finally { engine.setTimeout = schedule; }
  }

  function drop(move, guided) {
    const { boardTiles, locs: hand } = window;
    if (window.Modal?.isShowing || (window.Sidebar?.status && window.Sidebar.status !== 'hidden')) {
      return 'game dialog or menu';
    }
    const canvas = document.querySelector('#gameCanvas');
    const rect = canvas.getBoundingClientRect();
    if (document.hidden || window.XS?.isFrozen?.() ||
        document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2) !== canvas) {
      return 'game paused or covered';
    }
    const piece = hand[move.slot];
    const tile = boardTiles.flat()[move.anchor];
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
    if (!piece.container.worldVisible || (guided && piece.container.alpha < 0.9) ||
        (revealingTray && !guided && hand.some(p => p.container.alpha < 0.9))) {
      return 'tray animation';
    }
    // Address the selected tray object directly. Hit-testing a sliding hand
    // between animation frames can pick the adjacent piece or a power-up.
    // The game handles pickup, snapping, line clears, scoring, and redealing.
    function pointer(global) {
      return { isMouseEvent: true, event: { global, getLocalPosition: node => node.toLocal(global) } };
    }
    piece.container.emit('down', pointer(piece.wiggleContainer.toGlobal({ x: 0, y: 0 })));
    const end = pointer(dest);
    try { window.stage.emit('move', end); }
    finally { releasePiece(end, guided ? 0 : move.clearCount); }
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
      const placedLo = boardLo | bestPiece.lo, placedHi = boardHi | bestPiece.hi;
      const clearCount = bestPiece.checks.filter(([l, h]) => (placedLo & l) === l && (placedHi & h) === h).length;
      return { slot: bestSlot, anchor: bestPiece.anchor, expected, clearCount };
    };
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
    clearSpeed: 50,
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
    let lastYield = started;
    while (active()) {
      const state = readState();
      const move = chooseMove(state);
      if (!move) { console.info('Hex player finished. No legal moves remain.'); return; }
      const attemptedAt = performance.now();
      let announced = false;
      while (active()) {
        const blocked = drop(move, state.tutorial.length > 0);
        if (!blocked) {
          const observed = readState();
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
        const reason = blocked || 'Waiting for the game to unlock the tray';
        if (elapsed > 90000) throw new Error(reason);
        if (elapsed > 2000 && !announced) {
          console.info(`Hex player waiting (${reason}).`);
          announced = true;
        }
        await wait(blocked ? 40 : 8);
        const current = readState();
        if (current.board !== state.board || current.shapes.join() !== state.shapes.join()) break;
      }
      // Yield regularly for rendering, input and stop(), including during a
      // streak of legal drops that can all complete in the same browser task.
      if (performance.now() - lastYield >= 8) {
        await wait(0);
        lastYield = performance.now();
      }
    }
  }
  console.info('Hex player started. Use hexBot.stop() to stop it and hexBot.moves to see verified placements.');
  play().catch(error => console.error('Hex player stopped.', error)).finally(() => { running = false; });
})();
