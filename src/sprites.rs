/// Monochrome bitmap. One pixel is one terminal column wide and half a row tall.
#[derive(Clone, Debug)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    px: Vec<bool>,
}

impl Sprite {
    pub fn parse(rows: &[&str]) -> Self {
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        let mut px = vec![false; (w * h) as usize];
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                px[y * w as usize + x] = c == b'#';
            }
        }
        Self { w, h, px }
    }

    pub fn get(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.px[(y * self.w + x) as usize]
    }

    /// Places sprites side by side, bottom-aligned, `gap` pixels apart.
    pub fn row(parts: &[&Sprite], gap: i32) -> Self {
        let h = parts.iter().map(|s| s.h).max().unwrap_or(0);
        let w = parts.iter().map(|s| s.w).sum::<i32>() + gap * (parts.len() as i32 - 1).max(0);
        let mut px = vec![false; (w * h) as usize];
        let mut ox = 0;
        for s in parts {
            let oy = h - s.h;
            for y in 0..s.h {
                for x in 0..s.w {
                    if s.get(x, y) {
                        px[((oy + y) * w + ox + x) as usize] = true;
                    }
                }
            }
            ox += s.w + gap;
        }
        Self { w, h, px }
    }
}

/// Pixel-exact collision test between two sprites placed at the given top-left positions.
pub fn overlaps(a: &Sprite, ax: i32, ay: i32, b: &Sprite, bx: i32, by: i32) -> bool {
    let (x0, x1) = (ax.max(bx), (ax + a.w).min(bx + b.w));
    let (y0, y1) = (ay.max(by), (ay + a.h).min(by + b.h));
    (y0..y1).any(|y| (x0..x1).any(|x| a.get(x - ax, y - ay) && b.get(x - bx, y - by)))
}

pub struct Sprites {
    pub stand: Sprite,
    pub run: [Sprite; 2],
    pub duck: [Sprite; 2],
    pub dead: Sprite,
    pub cactus_small: Sprite,
    pub cactus_large: Sprite,
    pub bird: [Sprite; 2],
    pub cloud: Sprite,
}

const DINO_BODY: [&str; 10] = [
    "......######",
    ".....##.####",
    ".....#######",
    ".....###....",
    ".....######.",
    "#...#####...",
    "#..#######..",
    "##########..",
    ".########...",
    "..######....",
];

fn dino(body: &[&str], legs: [&str; 2]) -> Sprite {
    let rows: Vec<&str> = body.iter().copied().chain(legs).collect();
    Sprite::parse(&rows)
}

fn duck(legs: [&str; 2]) -> Sprite {
    let body = [
        "...........######",
        "#..#######.##.###",
        "##.##############",
        ".############....",
    ];
    let rows: Vec<&str> = body.iter().copied().chain(legs).collect();
    Sprite::parse(&rows)
}

impl Sprites {
    pub fn new() -> Self {
        let mut dead_body = DINO_BODY;
        dead_body[1] = ".....#..####";
        dead_body[2] = ".....##.####";
        Self {
            stand: dino(&DINO_BODY, ["...#..#.....", "...##.##...."]),
            run: [
                dino(&DINO_BODY, ["...#..#.....", "...##......."]),
                dino(&DINO_BODY, ["...#..#.....", "......##...."]),
            ],
            duck: [
                duck(["...##.###........", "...#....##......."]),
                duck(["...###.##........", "....##...#......."]),
            ],
            dead: dino(&dead_body, ["...#..#.....", "...##.##...."]),
            cactus_small: Sprite::parse(&[
                "..#..", "..#.#", "#.#.#", "#.###", "###..", "..#..", "..#..", "..#..",
            ]),
            cactus_large: Sprite::parse(&[
                "...#...", "..###..", "..###.#", "#.###.#", "#.###.#", "#.#####", "###....",
                "..###..", "..###..", "..###..", "..###..",
            ]),
            bird: [
                Sprite::parse(&[
                    "....##.....",
                    "....###....",
                    "....####...",
                    "..#.#####..",
                    ".##########",
                    "####.######",
                    "......####.",
                    "...........",
                    "...........",
                ]),
                Sprite::parse(&[
                    "...........",
                    "...........",
                    "...........",
                    "..#........",
                    ".##########",
                    "###########",
                    "....####...",
                    "....###....",
                    "....##.....",
                ]),
            ],
            cloud: Sprite::parse(&[
                ".....####....",
                "...########..",
                ".###########.",
                "#############",
            ]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_is_pixel_exact() {
        let a = Sprite::parse(&["#.", ".."]);
        let b = Sprite::parse(&[".#", "##"]);
        assert!(!overlaps(&a, 0, 0, &b, 0, 0));
        assert!(overlaps(&a, 0, 0, &b, -1, 0));
        assert!(!overlaps(&a, 0, 0, &b, 5, 5));
    }

    #[test]
    fn row_is_bottom_aligned() {
        let tall = Sprite::parse(&["#", "#"]);
        let short = Sprite::parse(&["#"]);
        let r = Sprite::row(&[&tall, &short], 1);
        assert_eq!((r.w, r.h), (3, 2));
        assert!(!r.get(2, 0) && r.get(2, 1) && !r.get(1, 1));
    }
}
