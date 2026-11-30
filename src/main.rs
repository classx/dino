mod game;
mod render;
mod rng;
mod sprites;

use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::{
    cursor::{Hide, Show},
    event::{
        self, Event, KeyCode, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags,
        PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
    style::ResetColor,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

use game::Game;
use render::{Screen, Theme};

const FRAME: Duration = Duration::from_micros(16_667);
/// Without key-release events a held key is seen only via auto-repeat, so ducking lingers this long.
const DUCK_HOLD: Duration = Duration::from_millis(550);

fn main() -> io::Result<()> {
    let enhanced = setup()?;
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore(enhanced);
        default_hook(info);
    }));
    let result = run(enhanced);
    restore(enhanced)?;
    result
}

fn setup() -> io::Result<bool> {
    terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, Hide)?;
    let enhanced = terminal::supports_keyboard_enhancement().unwrap_or(false);
    if enhanced {
        execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            )
        )?;
    }
    Ok(enhanced)
}

fn restore(enhanced: bool) -> io::Result<()> {
    let mut out = io::stdout();
    if enhanced {
        execute!(out, PopKeyboardEnhancementFlags)?;
    }
    execute!(out, ResetColor, Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()
}

fn run(enhanced: bool) -> io::Result<()> {
    let mut out = BufWriter::with_capacity(1 << 16, io::stdout());
    let (cols, rows) = terminal::size()?;
    let (cols, rows) = (cols as i32, rows as i32);
    let mut saved_hi = load_hi();
    let mut game = Game::new(cols, rows, saved_hi, seed());
    let mut screen = Screen::new(cols, rows);
    let mut theme = Theme::Native;
    let mut down_held = false;
    let mut duck_until = Instant::now();
    let mut last = Instant::now();

    loop {
        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Key(key) => {
                    let pressed = key.kind != KeyEventKind::Release;
                    match key.code {
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(());
                        }
                        KeyCode::Char('q') | KeyCode::Esc if pressed => return Ok(()),
                        KeyCode::Char(' ') | KeyCode::Up | KeyCode::Char('w') if pressed => {
                            duck_until = Instant::now();
                            game.jump();
                        }
                        KeyCode::Down | KeyCode::Char('s') => {
                            down_held = pressed;
                            if pressed {
                                duck_until = Instant::now() + DUCK_HOLD;
                            }
                        }
                        KeyCode::Char('p') if pressed => game.toggle_pause(),
                        KeyCode::Char('t') if pressed => theme = theme.toggle(),
                        _ => {}
                    }
                }
                Event::Resize(c, r) => {
                    game.resize(c as i32, r as i32);
                    screen.resize(c as i32, r as i32);
                }
                _ => {}
            }
        }

        let now = Instant::now();
        game.set_duck(if enhanced {
            down_held
        } else {
            now < duck_until
        });
        game.tick((now - last).as_secs_f32().min(0.05));
        last = now;
        if game.hi > saved_hi {
            saved_hi = game.hi;
            save_hi(saved_hi);
        }

        render::draw(&game, &mut screen);
        screen.present(&mut out, theme, game.night())?;

        let spent = now.elapsed();
        if spent < FRAME {
            event::poll(FRAME - spent)?;
        }
    }
}

fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

fn hi_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("dino").join("highscore"))
}

fn load_hi() -> u32 {
    hi_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn save_hi(hi: u32) {
    if let Some(path) = hi_path() {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::File::create(path).and_then(|mut f| writeln!(f, "{hi}"));
    }
}
