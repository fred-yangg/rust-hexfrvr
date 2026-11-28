import assert from 'node:assert/strict';
import test from 'node:test';
import consolePlayer from './hex-console.js';

const choose = consolePlayer.createSolver();

test('depth-three search agrees with native Rust placements and line clears', () => {
  const shapes = ['231', '431', '8421'];
  for (const [board, slot, expected] of [
    ['f2216f453f89829', 0, 'f2216fc58009008'],
    ['18f73729a0828ab5', 1, '18f73739a8828294'],
  ]) {
    assert.deepEqual(choose({ board, shapes, tutorial: [] }), { slot, anchor: 18, expected, depth: 3 });
  }
});

test('duplicate dots remain usable and the search falls back to its deepest continuation', () => {
  let bits = 0n, i = 0n;
  for (let row = 0; row < 9; row++) {
    for (let col = Math.max(0, row - 4); col <= Math.min(8, row + 4); col++, i++) {
      if ((row + col) % 3 === 0) bits |= 1n << i;
    }
  }
  const board = bits.toString(16);
  for (const [shapes, depth] of [[['1', '1', '1'], 3], [['1', 'f', '1'], 2], [['f', '1', 'f'], 1]]) {
    assert.equal(choose({ board, shapes, tutorial: [] }).depth, depth);
  }
  assert.equal(choose({ board, shapes: ['f', 'f', 'f'], tutorial: [] }), null);
});
