use super::{GameEngine, HEIGHT, WIDTH};

type Rgba = [u8; 4];

const RED: Rgba = [205, 32, 44, 255];
const DARK_RED: Rgba = [140, 20, 32, 255];
const WHITE: Rgba = [255, 255, 255, 255];
const SKIN: Rgba = [255, 208, 170, 255];
const BLACK: Rgba = [32, 26, 30, 255];
const GOLD: Rgba = [244, 200, 66, 255];
const BROWN: Rgba = [126, 82, 48, 255];
const LIGHT_BROWN: Rgba = [176, 122, 72, 255];
const ANTLER: Rgba = [222, 196, 150, 255];
const NOSE: Rgba = [255, 64, 64, 255];

pub const SNOW_GROUND: Rgba = [226, 238, 247, 255];

pub const TREE_POSITIONS: [(i32, i32); 7] = [
    (20, 22),
    (150, 20),
    (20, 64),
    (150, 134),
    (262, 30),
    (330, 110),
    (276, 176),
];

const SLEIGH_WIDTH: i32 = 44;
const FLAKES: u32 = 70;

impl GameEngine {
    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, x0: i32, y0: i32, mirror: bool, dx: i32, dy: i32, w: i32, h: i32, c: Rgba) {
        let px = if mirror { x0 + SLEIGH_WIDTH - dx - w } else { x0 + dx };
        self.draw_rect(px, y0 + dy, w, h, c);
    }

    fn draw_reindeer(&mut self, x0: i32, y0: i32, mirror: bool, ox: i32, lead: bool) {
        let step = if (self.tick / 6) % 2 == 0 { 0 } else { 1 };
        self.part(x0, y0, mirror, ox, 6, 9, 5, BROWN);
        self.part(x0, y0, mirror, ox + 1, 9, 7, 1, LIGHT_BROWN);
        self.part(x0, y0, mirror, ox - 1, 6, 1, 2, WHITE);
        for leg in [1 + step, 3 - step, 6 + step, 8 - step] {
            self.part(x0, y0, mirror, ox + leg - 1, 11, 1, 3, BROWN);
        }
        self.part(x0, y0, mirror, ox + 8, 3, 3, 4, BROWN);
        self.part(x0, y0, mirror, ox + 10, 3, 2, 3, BROWN);
        self.part(x0, y0, mirror, ox + 10, 3, 1, 1, BLACK);
        let nose = if lead && (self.tick / 10) % 2 == 0 { NOSE } else if lead { DARK_RED } else { BLACK };
        self.part(x0, y0, mirror, ox + 11, 4, 1, 1, nose);
        self.part(x0, y0, mirror, ox + 9, 0, 1, 3, ANTLER);
        self.part(x0, y0, mirror, ox + 11, 0, 1, 3, ANTLER);
        self.part(x0, y0, mirror, ox + 8, 1, 1, 1, ANTLER);
        self.part(x0, y0, mirror, ox + 12, 1, 1, 1, ANTLER);
    }

    pub(crate) fn draw_santa_sleigh(&mut self, x: i32, y: i32) {
        let mirror = self.facing_left;
        let x0 = x + 8 - SLEIGH_WIDTH / 2;
        let y0 = y - 4;
        self.part(x0, y0, mirror, 0, 11, 1, 2, GOLD);
        self.part(x0, y0, mirror, 1, 13, 18, 1, GOLD);
        self.part(x0, y0, mirror, 2, 8, 15, 5, RED);
        self.part(x0, y0, mirror, 2, 12, 15, 1, DARK_RED);
        self.part(x0, y0, mirror, 1, 6, 2, 3, RED);
        self.part(x0, y0, mirror, 3, 5, 4, 4, LIGHT_BROWN);
        self.part(x0, y0, mirror, 4, 4, 2, 1, BROWN);
        self.part(x0, y0, mirror, 8, 1, 5, 2, RED);
        self.part(x0, y0, mirror, 6, 2, 2, 2, WHITE);
        self.part(x0, y0, mirror, 8, 3, 5, 1, WHITE);
        self.part(x0, y0, mirror, 9, 4, 4, 2, SKIN);
        self.part(x0, y0, mirror, 9, 6, 4, 2, WHITE);
        self.part(x0, y0, mirror, 8, 7, 5, 3, RED);
        self.part(x0, y0, mirror, 8, 8, 5, 1, BLACK);
        self.part(x0, y0, mirror, 15, 9, 4, 1, GOLD);
        self.part(x0, y0, mirror, 29, 9, 3, 1, GOLD);
        self.draw_reindeer(x0, y0, mirror, 18, false);
        self.draw_reindeer(x0, y0, mirror, 31, true);
    }

    fn draw_tree(&mut self, x: i32, y: i32) {
        const DARK: Rgba = [22, 104, 58, 255];
        const LIGHT: Rgba = [38, 146, 78, 255];
        self.draw_rect(x + 6, y + 18, 4, 6, BROWN);
        for row in 0..18 {
            let half = 1 + row * 7 / 18;
            let tier = row / 6;
            let color = if tier % 2 == 0 { LIGHT } else { DARK };
            self.draw_rect(x + 8 - half, y + row, half * 2, 1, color);
            if row % 6 == 0 {
                self.draw_rect(x + 8 - half, y + row, half * 2, 1, WHITE);
            }
        }
        let blink = (self.tick / 12) % 2 == 0;
        let (a, b) = if blink { (RED, GOLD) } else { (GOLD, RED) };
        self.draw_rect(x + 6, y + 8, 2, 2, a);
        self.draw_rect(x + 9, y + 12, 2, 2, b);
        self.draw_rect(x + 5, y + 15, 2, 2, b);
        self.draw_rect(x + 7, y + 5, 1, 1, a);
        self.draw_rect(x + 7, y - 3, 2, 3, GOLD);
    }

    pub(crate) fn draw_trees(&mut self, camera_x: i32, camera_y: i32) {
        for (x, y) in TREE_POSITIONS {
            let (sx, sy) = (x - camera_x, y - camera_y);
            if sx > -20 && sx < WIDTH as i32 + 4 && sy > -30 && sy < HEIGHT as i32 + 4 {
                self.draw_tree(sx, sy);
            }
        }
    }

    pub(crate) fn draw_snowfall(&mut self) {
        for i in 0..FLAKES {
            let hash = i.wrapping_mul(2_654_435_761).rotate_left(7);
            let speed = 1 + i % 3;
            let base_x = (hash >> 4) % WIDTH as u32;
            let sway = ((self.tick / 8 + i) % 4) as i32 - 1;
            let x = (base_x as i32 + sway).rem_euclid(WIDTH as i32);
            let y = ((self.tick * speed / 2 + (hash >> 12) % HEIGHT as u32) % HEIGHT as u32) as i32;
            let (size, color) = if i % 5 == 0 {
                (2, WHITE)
            } else {
                (1, [208, 226, 255, 255])
            };
            self.draw_rect(x, y, size, size, color);
        }
    }
}