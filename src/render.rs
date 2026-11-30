use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, Print, SetBackgroundColor, SetForegroundColor},
    terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
};

use crate::game::{Game, MIN_COLS, MIN_ROWS, State};
use crate::rng::hash;
use crate::sprites::Sprite;

const BG: u8 = 0;
const FG: u8 = 1;
const CLOUD: u8 = 2;
const HINT: u8 = 3;

const DAY: [Color; 4] = [
    Color::Rgb {
        r: 247,
        g: 247,
        b: 247,
    },
    Color::Rgb {
        r: 83,
        g: 83,
        b: 83,
    },
    Color::Rgb {
        r: 218,
        g: 218,
        b: 218,
    },
    Color::Rgb {
        r: 150,
        g: 150,
        b: 150,
    },
];
const NIGHT: [Color; 4] = [
    Color::Rgb {
        r: 32,
        g: 33,
        b: 36,
    },
    Color::Rgb {
        r: 230,
        g: 230,
        b: 230,
    },
    Color::Rgb {
        r: 70,
        g: 70,
        b: 74,
    },
    Color::Rgb {
        r: 120,
        g: 120,
        b: 124,
    },
];
/// Terminal's own background and foreground; night mode is not applied since they are unknown.
const NATIVE: [Color; 4] = [Color::Reset, Color::Reset, Color::DarkGrey, Color::DarkGrey];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Native,
    Light,
}

impl Theme {
    pub fn toggle(self) -> Self {
        match self {
            Theme::Native => Theme::Light,
            Theme::Light => Theme::Native,
        }
    }

    fn palette(self, night: bool) -> [Color; 4] {
        match (self, night) {
            (Theme::Native, _) => NATIVE,
            (Theme::Light, false) => DAY,
            (Theme::Light, true) => NIGHT,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    ch: char,
    fg: u8,
    bg: u8,
}

/// Maps two stacked pixels to a cell. In the native theme FG and BG are both `Color::Reset`,
/// which means "terminal foreground" only in the fg slot and "terminal background" only in
/// the bg slot, so FG must never be emitted as a background and BG never as a foreground.
fn pixel_cell(top: u8, bottom: u8) -> Cell {
    let (ch, fg, bg) = if top == bottom {
        if top == BG {
            (' ', FG, BG)
        } else {
            ('█', top, BG)
        }
    } else if top == BG {
        ('▄', bottom, BG)
    } else if bottom == BG {
        ('▀', top, BG)
    } else if bottom == FG {
        ('▄', FG, top)
    } else {
        ('▀', top, bottom)
    };
    Cell { ch, fg, bg }
}

/// Off-screen canvas of half-row pixels plus a text layer, flushed as a diff against the last frame.
pub struct Screen {
    cols: i32,
    rows: i32,
    px: Vec<u8>,
    text: Vec<Option<(char, u8)>>,
    prev: Vec<Cell>,
    prev_palette: [Color; 4],
}

impl Screen {
    pub fn new(cols: i32, rows: i32) -> Self {
        let mut s = Self {
            cols: 0,
            rows: 0,
            px: Vec::new(),
            text: Vec::new(),
            prev: Vec::new(),
            prev_palette: NATIVE,
        };
        s.resize(cols, rows);
        s
    }

    pub fn resize(&mut self, cols: i32, rows: i32) {
        self.cols = cols;
        self.rows = rows;
        self.px = vec![BG; (cols * rows * 2) as usize];
        self.text = vec![None; (cols * rows) as usize];
        self.prev.clear();
    }

    fn clear(&mut self) {
        self.px.fill(BG);
        self.text.fill(None);
    }

    fn plot(&mut self, x: i32, y: i32, color: u8) {
        if x >= 0 && y >= 0 && x < self.cols && y < self.rows * 2 {
            self.px[(y * self.cols + x) as usize] = color;
        }
    }

    fn blit(&mut self, sprite: &Sprite, x: i32, y: i32, color: u8) {
        for sy in 0..sprite.h {
            for sx in 0..sprite.w {
                if sprite.get(sx, sy) {
                    self.plot(x + sx, y + sy, color);
                }
            }
        }
    }

    fn print(&mut self, col: i32, row: i32, s: &str, color: u8) {
        for (i, ch) in s.chars().enumerate() {
            let x = col + i as i32;
            if x >= 0 && x < self.cols && row >= 0 && row < self.rows {
                self.text[(row * self.cols + x) as usize] = Some((ch, color));
            }
        }
    }

    fn print_centered(&mut self, row: i32, s: &str, color: u8) {
        let col = (self.cols - s.chars().count() as i32) / 2;
        self.print(col, row, s, color);
    }

    fn cell(&self, col: i32, row: i32) -> Cell {
        if let Some((ch, fg)) = self.text[(row * self.cols + col) as usize] {
            return Cell { ch, fg, bg: BG };
        }
        let top = self.px[(row * 2 * self.cols + col) as usize];
        let bottom = self.px[((row * 2 + 1) * self.cols + col) as usize];
        pixel_cell(top, bottom)
    }

    pub fn present(&mut self, out: &mut impl Write, theme: Theme, night: bool) -> io::Result<()> {
        let palette = theme.palette(night);
        let full =
            self.prev.len() != (self.cols * self.rows) as usize || palette != self.prev_palette;
        self.prev_palette = palette;
        let mut next = Vec::with_capacity((self.cols * self.rows) as usize);
        let (mut fg, mut bg) = (None, None);
        let mut cursor = None;
        queue!(out, BeginSynchronizedUpdate)?;
        for row in 0..self.rows {
            for col in 0..self.cols {
                let cell = self.cell(col, row);
                let i = next.len();
                next.push(cell);
                if !full && self.prev[i] == cell {
                    continue;
                }
                if cursor != Some((col, row)) {
                    queue!(out, MoveTo(col as u16, row as u16))?;
                }
                if bg != Some(cell.bg) {
                    queue!(out, SetBackgroundColor(palette[cell.bg as usize]))?;
                    bg = Some(cell.bg);
                }
                if cell.ch != ' ' && fg != Some(cell.fg) {
                    queue!(out, SetForegroundColor(palette[cell.fg as usize]))?;
                    fg = Some(cell.fg);
                }
                queue!(out, Print(cell.ch))?;
                cursor = Some((col + 1, row));
            }
        }
        queue!(out, EndSynchronizedUpdate)?;
        out.flush()?;
        self.prev = next;
        Ok(())
    }
}

pub fn draw(game: &Game, screen: &mut Screen) {
    screen.clear();
    if game.too_small() {
        screen.print_centered(
            game.rows / 2,
            &format!("Terminal too small: need {MIN_COLS}x{MIN_ROWS}"),
            FG,
        );
        return;
    }
    let ground = game.ground;

    for c in &game.clouds {
        screen.blit(&game.sprites.cloud, c.x.round() as i32, c.y, CLOUD);
    }

    let offset = game.distance as i64;
    for x in 0..game.cols {
        screen.plot(x, ground, FG);
        let h = hash((offset + x as i64) as u64);
        if h.is_multiple_of(9) {
            screen.plot(x, ground + 2, FG);
        } else if h.is_multiple_of(13) {
            screen.plot(x, ground + 3, FG);
        }
    }

    for o in &game.obstacles {
        let (x, y) = game.obstacle_pos(o);
        screen.blit(o.sprite(game.time), x, y, FG);
    }
    let (x, y) = game.dino_pos();
    screen.blit(game.dino_sprite(), x, y, FG);

    let score = if game.score_visible() {
        format!("{:05}", game.score())
    } else {
        " ".repeat(5)
    };
    let hud = if game.hi > 0 {
        format!("HI {:05}  {score}", game.hi)
    } else {
        score
    };
    screen.print(game.cols - hud.len() as i32 - 2, 1, &hud, FG);

    let msg_row = game.rows / 3;
    match game.state {
        State::Ready => screen.print_centered(msg_row, "Press SPACE or UP to start", FG),
        State::Paused => screen.print_centered(msg_row, "P A U S E D", FG),
        State::GameOver => {
            screen.print_centered(msg_row, "G A M E   O V E R", FG);
            screen.print_centered(msg_row + 2, "SPACE - restart    Q - quit", FG);
        }
        State::Running => {}
    }
    screen.print_centered(
        game.rows - 1,
        "SPACE/UP jump  DOWN duck  P pause  T theme  Q quit",
        HINT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_cells_keep_reset_colors_in_their_slots() {
        for top in [BG, FG, CLOUD] {
            for bottom in [BG, FG, CLOUD] {
                let c = pixel_cell(top, bottom);
                assert_ne!(c.bg, FG, "FG as background for ({top}, {bottom})");
                assert!(
                    c.ch == ' ' || c.fg != BG,
                    "BG as foreground for ({top}, {bottom})"
                );
                let shown = |upper: bool| match c.ch {
                    ' ' => c.bg,
                    '█' => c.fg,
                    '▀' => {
                        if upper {
                            c.fg
                        } else {
                            c.bg
                        }
                    }
                    '▄' => {
                        if upper {
                            c.bg
                        } else {
                            c.fg
                        }
                    }
                    ch => panic!("unexpected {ch}"),
                };
                assert_eq!((shown(true), shown(false)), (top, bottom));
            }
        }
    }
}
