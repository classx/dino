# Changelog

## [0.2.1] - 2026-11-16

### Fixed
- Native theme: parts of the dino and obstacles were invisible because filled cells were
  drawn as a background-colored space, and `Color::Reset` as a background means the
  terminal background. Filled pixels are now always drawn as foreground (`█`, `▀`, `▄`).

## [0.2.0] - 2026-11-16

### Added
- Native theme (default): uses the terminal's own background and foreground colors.
- `T` key toggles between the native and the light (Chrome-like) theme.

### Changed
- Night mode applies only to the light theme.

## [0.1.0] - 2026-11-16

### Added
- Terminal T-Rex runner: running, jumping, ducking and fast drop.
- Small and large cactus groups, pterodactyls at three heights (score >= 300).
- Gradual speed-up, parallax clouds, scrolling ground texture.
- Pixel-exact collisions on a half-block pixel canvas with diff-based rendering.
- Score with flash every 100 points, persistent high score, night mode every 700 points.
- Pause, terminal resize handling, minimum size check.
- Tests verifying every obstacle the game can spawn is passable.
- Makefile targets: build, test, lint, release.
