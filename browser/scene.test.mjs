import assert from 'node:assert/strict';
import test from 'node:test';
import { readOrPlay } from './scene.mjs';

test('forced moves are specific to the two active tutorial positions', t => {
  const pieces = [
    { tiles: [[1], [1, 1], [1]] },
    { tiles: [[1], [1, 1], [, 1]] },
    { tiles: [[1], [, 1], [, 1], [, , 1]] },
  ];
  function board(hex) {
    let index = 0n;
    return Array.from({ length: 9 }, (_, row) =>
      Array.from({ length: 9 - Math.abs(4 - row) }, () => ({
        used: Boolean(BigInt('0x' + hex) & (1n << index++)),
      })));
  }

  const scene = { locs: pieces, boardTiles: board('ce02010080867b'), SaveData: { store: {} } };
  t.after(() => { delete globalThis.window; });
  globalThis.window = scene;
  assert.deepEqual(readOrPlay().tutorial, [1, 46]);
  scene.SaveData.store.completedTutorial = true;
  assert.deepEqual(readOrPlay().tutorial, []);
  scene.SaveData.store.completedTutorial = false;
  scene.boardTiles = board('80242010080867b');
  scene.locs = [pieces[0], pieces[2], pieces[2]];
  assert.deepEqual(readOrPlay().tutorial, [0, 2]);
  scene.boardTiles = board('0');
  assert.deepEqual(readOrPlay().tutorial, []);
});
