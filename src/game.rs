use crate::rng::Rng;
use crate::sprites::{Sprite, Sprites, overlaps};

pub const MIN_COLS: i32 = 50;
pub const MIN_ROWS: i32 = 22;
pub const DINO_X: i32 = 4;

// Units: horizontal pixel = 1 column, vertical pixel = half a row.
const GRAVITY: f32 = 420.0;
const JUMP_VELOCITY: f32 = 130.0;
const FAST_DROP: f32 = 3.0;
const AIRTIME: f32 = 2.0 * JUMP_VELOCITY / GRAVITY;
const START_SPEED: f32 = 40.0;
const MAX_SPEED: f32 = 90.0;
const ACCELERATION: f32 = 0.6;
const SCORE_PER_PIXEL: f32 = 0.25;
const BIRD_MIN_SCORE: u32 = 300;
const BIRD_LIFTS: [i32; 3] = [1, 7, 13];
const NIGHT_EVERY: u32 = 700;
const CLOUD_PARALLAX: f32 = 0.2;
const RESTART_DELAY: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Ready,
    Running,
    Paused,
    GameOver,
}

pub struct Obstacle {
    pub x: f32,
    /// Height of the sprite bottom above the ground, in pixels.
    pub lift: i32,
    frames: Vec<Sprite>,
    speed_bonus: f32,
}

impl Obstacle {
    pub fn sprite(&self, time: f32) -> &Sprite {
        &self.frames[(time * 5.0) as usize % self.frames.len()]
    }

    fn width(&self) -> i32 {
        self.frames.iter().map(|s| s.w).max().unwrap_or(0)
    }
}

pub struct Cloud {
    pub x: f32,
    pub y: i32,
}

pub struct Game {
    pub cols: i32,
    pub rows: i32,
    /// Pixel row of the ground line.
    pub ground: i32,
    pub state: State,
    pub sprites: Sprites,
    pub obstacles: Vec<Obstacle>,
    pub clouds: Vec<Cloud>,
    /// Total scrolled distance, used for the ground texture.
    pub distance: f32,
    pub hi: u32,
    /// Animation clock; advances only while running.
    pub time: f32,
    speed: f32,
    score: f32,
    dino_y: f32,
    dino_vy: f32,
    ducking: bool,
    flash: f32,
    dead_for: f32,
    next_obstacle: f32,
    next_cloud: f32,
    rng: Rng,
}

impl Game {
    pub fn new(cols: i32, rows: i32, hi: u32, seed: u64) -> Self {
        let mut game = Self {
            cols,
            rows,
            ground: 0,
            state: State::Ready,
            sprites: Sprites::new(),
            obstacles: Vec::new(),
            clouds: Vec::new(),
            distance: 0.0,
            hi,
            time: 0.0,
            speed: START_SPEED,
            score: 0.0,
            dino_y: 0.0,
            dino_vy: 0.0,
            ducking: false,
            flash: 0.0,
            dead_for: 0.0,
            next_obstacle: 0.0,
            next_cloud: 0.0,
            rng: Rng::new(seed),
        };
        game.resize(cols, rows);
        for _ in 0..3 {
            let x = game.rng.range(0, cols) as f32;
            game.spawn_cloud(x);
        }
        game
    }

    pub fn resize(&mut self, cols: i32, rows: i32) {
        self.cols = cols;
        self.rows = rows;
        self.ground = 2 * (rows - 3);
        if self.state == State::Running && self.too_small() {
            self.state = State::Paused;
        }
    }

    pub fn too_small(&self) -> bool {
        self.cols < MIN_COLS || self.rows < MIN_ROWS
    }

    pub fn score(&self) -> u32 {
        self.score as u32
    }

    pub fn score_visible(&self) -> bool {
        self.flash <= 0.0 || (self.flash * 4.0) as i32 % 2 == 0
    }

    pub fn night(&self) -> bool {
        (self.score() / NIGHT_EVERY) % 2 == 1
    }

    pub fn jump(&mut self) {
        match self.state {
            State::Ready => {
                self.state = State::Running;
                self.dino_vy = JUMP_VELOCITY;
            }
            State::Running if self.dino_y <= 0.0 && self.dino_vy <= 0.0 => {
                self.dino_vy = JUMP_VELOCITY;
            }
            State::GameOver if self.dead_for >= RESTART_DELAY => self.restart(),
            _ => {}
        }
    }

    pub fn set_duck(&mut self, ducking: bool) {
        self.ducking = ducking;
    }

    pub fn toggle_pause(&mut self) {
        self.state = match self.state {
            State::Running => State::Paused,
            State::Paused if !self.too_small() => State::Running,
            s => s,
        };
    }

    fn restart(&mut self) {
        self.state = State::Running;
        self.obstacles.clear();
        self.speed = START_SPEED;
        self.score = 0.0;
        self.flash = 0.0;
        self.dino_y = 0.0;
        self.dino_vy = 0.0;
        self.next_obstacle = 0.0;
    }

    pub fn dino_sprite(&self) -> &Sprite {
        let s = &self.sprites;
        let frame = (self.time * 10.0) as usize % 2;
        match self.state {
            State::GameOver => &s.dead,
            State::Ready => &s.stand,
            _ if self.dino_y > 0.0 => &s.stand,
            _ if self.ducking => &s.duck[frame],
            _ => &s.run[frame],
        }
    }

    pub fn dino_pos(&self) -> (i32, i32) {
        let h = self.dino_sprite().h;
        (DINO_X, self.ground - self.dino_y.round() as i32 - h)
    }

    pub fn obstacle_pos(&self, o: &Obstacle) -> (i32, i32) {
        (
            o.x.round() as i32,
            self.ground - o.lift - o.sprite(self.time).h,
        )
    }

    pub fn tick(&mut self, dt: f32) {
        if self.state == State::GameOver {
            self.dead_for += dt;
        }
        if self.state != State::Running {
            return;
        }
        self.time += dt;
        self.speed = (self.speed + ACCELERATION * dt).min(MAX_SPEED);
        let dx = self.speed * dt;
        self.distance += dx;

        if self.dino_y > 0.0 || self.dino_vy > 0.0 {
            let mut gravity = GRAVITY;
            if self.ducking {
                self.dino_vy = self.dino_vy.min(0.0);
                gravity *= FAST_DROP;
            }
            self.dino_vy -= gravity * dt;
            self.dino_y += self.dino_vy * dt;
            if self.dino_y <= 0.0 {
                self.dino_y = 0.0;
                self.dino_vy = 0.0;
            }
        }

        for o in &mut self.obstacles {
            o.x -= dx * (1.0 + o.speed_bonus);
        }
        self.obstacles.retain(|o| o.x + o.width() as f32 > 0.0);
        self.next_obstacle -= dx;
        if self.next_obstacle <= 0.0 {
            self.spawn_obstacle();
        }

        for c in &mut self.clouds {
            c.x -= dx * CLOUD_PARALLAX;
        }
        let cloud_w = self.sprites.cloud.w as f32;
        self.clouds.retain(|c| c.x + cloud_w > 0.0);
        self.next_cloud -= dx * CLOUD_PARALLAX;
        if self.next_cloud <= 0.0 {
            self.spawn_cloud(self.cols as f32);
        }

        let before = self.score();
        self.score += dx * SCORE_PER_PIXEL;
        if self.score() / 100 > before / 100 {
            self.flash = 1.0;
        }
        self.flash -= dt;

        if self.collides() {
            self.state = State::GameOver;
            self.dead_for = 0.0;
            self.hi = self.hi.max(self.score());
        }
    }

    fn collides(&self) -> bool {
        let dino = self.dino_sprite();
        let (dx, dy) = self.dino_pos();
        self.obstacles.iter().any(|o| {
            let (ox, oy) = self.obstacle_pos(o);
            overlaps(dino, dx, dy, o.sprite(self.time), ox, oy)
        })
    }

    fn max_group(&self, large: bool) -> i32 {
        let steps = ((self.speed - START_SPEED) / 15.0) as i32;
        if large { 1 + steps / 2 } else { 1 + steps }.min(3)
    }

    fn make_cactus(&self, large: bool, count: i32) -> Obstacle {
        let one = if large {
            &self.sprites.cactus_large
        } else {
            &self.sprites.cactus_small
        };
        let parts = vec![one; count as usize];
        Obstacle {
            x: self.cols as f32,
            lift: 0,
            frames: vec![Sprite::row(&parts, 1)],
            speed_bonus: 0.0,
        }
    }

    fn make_bird(&self, lift: i32) -> Obstacle {
        Obstacle {
            x: self.cols as f32,
            lift,
            frames: self.sprites.bird.to_vec(),
            speed_bonus: 0.1,
        }
    }

    fn spawn_obstacle(&mut self) {
        let obstacle = if self.score() >= BIRD_MIN_SCORE && self.rng.unit() < 0.3 {
            let lift = BIRD_LIFTS[self.rng.range(0, BIRD_LIFTS.len() as i32) as usize];
            self.make_bird(lift)
        } else {
            let large = self.rng.unit() < 0.5;
            let count = self.rng.range(1, self.max_group(large) + 1);
            self.make_cactus(large, count)
        };
        let room = (obstacle.width() + self.sprites.stand.w) as f32;
        self.next_obstacle = room + self.speed * AIRTIME * (1.0 + self.rng.unit());
        self.obstacles.push(obstacle);
    }

    fn spawn_cloud(&mut self, x: f32) {
        let top = (self.ground - 40).max(3);
        let y = self.rng.range(2, top);
        self.clouds.push(Cloud { x, y });
        self.next_cloud = self.rng.range(30, 90) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Runs one obstacle past the dino; `jump_at` is the tick to jump on, `duck` holds duck.
    fn survives(
        speed: f32,
        obstacle: impl Fn(&Game) -> Obstacle,
        jump_at: Option<usize>,
        duck: bool,
    ) -> bool {
        let mut g = Game::new(120, 40, 0, 7);
        g.state = State::Running;
        g.speed = speed;
        g.next_obstacle = f32::INFINITY;
        let mut o = obstacle(&g);
        o.x = (DINO_X + 60) as f32;
        g.obstacles.push(o);
        g.set_duck(duck);
        for tick in 0..1000 {
            if Some(tick) == jump_at {
                g.jump();
            }
            g.tick(DT);
            if g.state == State::GameOver {
                return false;
            }
            if g.obstacles.is_empty() {
                return true;
            }
        }
        unreachable!("obstacle never passed");
    }

    fn jumpable(speed: f32, obstacle: impl Fn(&Game) -> Obstacle) -> bool {
        (0..200).any(|t| survives(speed, &obstacle, Some(t), false))
    }

    #[test]
    fn every_cactus_group_can_be_jumped() {
        let mut speed = START_SPEED;
        while speed <= MAX_SPEED {
            let mut g = Game::new(120, 40, 0, 1);
            g.speed = speed;
            for large in [false, true] {
                for n in 1..=g.max_group(large) {
                    assert!(
                        jumpable(speed, |g| g.make_cactus(large, n)),
                        "speed {speed}: {n} x {} cactus",
                        if large { "large" } else { "small" }
                    );
                }
            }
            speed += 5.0;
        }
    }

    #[test]
    fn birds_require_the_right_move() {
        let [low, mid, high] = BIRD_LIFTS;
        for speed in [START_SPEED, MAX_SPEED] {
            assert!(!survives(speed, |g| g.make_bird(low), None, false));
            assert!(jumpable(speed, |g| g.make_bird(low)));
            assert!(!survives(speed, |g| g.make_bird(mid), None, false));
            assert!(survives(speed, |g| g.make_bird(mid), None, true));
            assert!(survives(speed, |g| g.make_bird(high), None, false));
        }
    }

    #[test]
    fn standing_still_hits_a_cactus() {
        assert!(!survives(
            START_SPEED,
            |g| g.make_cactus(false, 1),
            None,
            false
        ));
    }
}
