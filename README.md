# dino

Terminal clone of the Chrome offline T-Rex runner, written in Rust (`crossterm`).

Graphics use half-block characters (`▀`), so each terminal cell holds two pixels.
Requires a terminal of at least 50x22; the light theme needs true color.

## Controls

| Key | Action |
|-----|--------|
| `Space` / `↑` / `W` | jump (start / restart) |
| `↓` / `S` | duck; in the air — fast drop |
| `P` | pause |
| `T` | toggle theme: native terminal colors (default) / light |
| `Q` / `Esc` | quit |

In terminals without key-release events (no kitty keyboard protocol) ducking lasts ~0.5 s after the last key repeat.

Cacti, pterodactyls from 300 points, speed-up over time, night mode every 700 points (light theme only).
High score is stored in `$XDG_DATA_HOME/dino/highscore` (default `~/.local/share/dino/highscore`).

## Make targets

- `make build` — debug build
- `make test` — tests
- `make lint` — `cargo fmt --check` + `clippy -D warnings`
- `make release` — lint + test + optimized build (`target/release/dino`)
