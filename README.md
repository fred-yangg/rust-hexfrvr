# Hex FRVR browser player

The browser player runs the Rust Void Cohesion depth-3 strategy against the live [Hex FRVR game](https://frvr.com/play/hex/). It reads the 61 occupied or empty cells and the three visible shapes, then sends pickup, move, and release events through the game's own drag handlers. Each placement must produce the board that Rust predicted, including simultaneous line clears.

## Paste into the browser console

1. Open [Hex FRVR](https://frvr.com/play/hex/) and open the browser's developer console.
2. In the console's execution-context or frame selector, select `hex.frvr.com`. The board runs in that iframe.
3. Copy the entire contents of [hex-console.js](browser/hex-console.js), paste into the console, and press Enter. On macOS you can copy the file from the repository directory with `pbcopy < browser/hex-console.js`.

The script runs entirely in the tab. It recognizes the tutorial when present and can pick up a game in progress. Enter `hexBot.moves` to see verified placements and `hexBot.stop()` to stop. Paste the file again to resume. Refreshing the page ends the session.

This version implements Void Cohesion depth 3 in JavaScript and picks the first equally ranked move. It requires a modern JavaScript console with BigInt support and access to the game frame.

## Run the native Rust player

Install Node.js 22 or later and a Rust toolchain that can build this repository. From the repository directory, run the following once.

```sh
npm ci
npx playwright install chromium
```

Start a visible game window with the following command. Cargo builds the release solver on first use.

```sh
npm run play
```

Press Ctrl+C to stop. The default window uses a separate Chromium profile in `target/hex-browser-profile`. FRVR can resume its saved game on the next launch. To select a different profile, pass `--profile DIR`.

The player recognizes the two forced tutorial positions when they appear. On a regular board it starts solving immediately. It searches the current three pieces again after each redeal. If every branch ends before the third move, it uses the deepest playable continuation. A game with no legal placements ends the run.

For a bounded run or a headless benchmark, specify a move limit. The terminal reports verified moves per second.

```sh
npm run play -- --moves 100
npm run play -- --headless --moves 100
```

## Attach to an open game

Start a Chromium-based browser with a dedicated profile and a local remote-debugging port. On macOS with Vivaldi installed, use the following command.

```sh
open -na "Vivaldi" --args --remote-debugging-port=9222 \
  --user-data-dir="$HOME/hex-frvr-browser" https://frvr.com/play/hex/
```

With one Hex FRVR play tab open in that browser, run the following command.

```sh
npm run play -- --cdp http://127.0.0.1:9222
```

The player uses the current position and leaves the attached window open when it exits. Keep the game tab visible. If a menu, ad, or dialog covers the game, the player waits up to 90 seconds for play to resume. An unexpected board change during a drop stops the run.

Both players share the scene adapter in `browser/hex-console.js`. Changes to FRVR's piece format or drag handling may require an adapter update.
