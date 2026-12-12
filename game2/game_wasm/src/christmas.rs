//! Tema Natal untuk Vector Valley Sprint 2.
//!
//! Semua gambar dibuat dari persegi piksel (tanpa file aset baru), jadi
//! Cargo.lock dan folder assets tidak berubah. Modul ini hanya menggambar;
//! posisi, tabrakan, inventori, dan jembatan tetap diatur oleh lib.rs.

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

/// Warna tanah bersalju (menggantikan rumput hijau).
pub const SNOW_GROUND: Rgba = [226, 238, 247, 255];

// ---- Isi peta (koordinat dunia dalam piksel) --------------------------------

/// Pohon: (x, y, skala). Skala 1 = 16x24, skala 2 = 32x48. Batang dan bagian
/// bawah pohon menjadi penghalang.
pub const TREES: [(i32, i32, i32); 11] = [
    (20, 22, 1),
    (150, 20, 1),
    (20, 64, 1),
    (24, 150, 1),
    (150, 166, 1),
    (60, 190, 1),
    (110, 204, 1),
    (256, 40, 1),
    (276, 204, 1),
    (352, 160, 1),
    (314, 150, 2),
];
/// Rumah: pojok kiri atas sprite 64x52.
const HOUSE: (i32, i32) = (296, 28);
/// Area penghalang rumah: (x, y, lebar, tinggi).
const HOUSE_SOLID: (i32, i32, i32, i32) = (298, 38, 60, 42);
/// Kado: (x, y, nomor warna). Ukuran 10x10.
pub const GIFTS: [(i32, i32, usize); 9] = [
    (306, 198, 0),
    (320, 204, 1),
    (340, 199, 2),
    (354, 205, 3),
    (298, 86, 0),
    (352, 88, 2),
    (42, 168, 1),
    (54, 176, 3),
    (176, 190, 2),
];
const SNOWMEN: [(i32, i32); 2] = [(262, 88), (70, 176)];
const LAMPS: [(i32, i32); 4] = [(184, 90), (248, 150), (308, 84), (344, 84)];
const CANES: [(i32, i32); 4] = [(314, 92), (334, 92), (176, 38), (30, 200)];
const MOUNDS: [(i32, i32); 6] = [(136, 200), (180, 220), (40, 230), (250, 220), (168, 176), (120, 150)];

const GIFT_COLORS: [(Rgba, Rgba); 4] = [
    ([205, 32, 44, 255], GOLD),
    ([36, 140, 76, 255], [205, 32, 44, 255]),
    ([60, 110, 200, 255], WHITE),
    ([140, 80, 190, 255], GOLD),
];
const WALL: Rgba = [156, 104, 66, 255];
const ICE: Rgba = [190, 225, 250, 255];
const SHADOW: Rgba = [196, 212, 234, 255];
const ORANGE: Rgba = [244, 140, 40, 255];

fn inside(px: f32, py: f32, x: i32, y: i32, w: i32, h: i32) -> bool {
    px >= x as f32 && px < (x + w) as f32 && py >= y as f32 && py < (y + h) as f32
}

/// Menjalankan `f` untuk tiap area penghalang (x, y, lebar, tinggi) dan
/// berhenti begitu ada yang mengembalikan true.
fn any_solid(mut f: impl FnMut(i32, i32, i32, i32) -> bool) -> bool {
    TREES.iter().any(|&(x, y, s)| f(x + 3 * s, y + 13 * s, 10 * s, 11 * s))
        || f(HOUSE_SOLID.0, HOUSE_SOLID.1, HOUSE_SOLID.2, HOUSE_SOLID.3)
        || GIFTS.iter().any(|&(x, y, _)| f(x, y + 2, 10, 8))
        || SNOWMEN.iter().any(|&(x, y)| f(x + 2, y + 10, 10, 10))
        || LAMPS.iter().any(|&(x, y)| f(x + 2, y + 14, 4, 4))
}

/// Benar jika titik dunia (px, py) berada di dalam benda yang tidak bisa
/// dilewati. Dipanggil dari `is_solid` di lib.rs.
pub fn solid_at(px: f32, py: f32) -> bool {
    any_solid(|x, y, w, h| inside(px, py, x, y, w, h))
}

/// Benar jika persegi dunia (x0, y0)-(x1, y1) menyentuh penghalang.
pub fn box_hits(x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
    any_solid(|x, y, w, h| {
        (x as f32) < x1 && ((x + w) as f32) > x0 && (y as f32) < y1 && ((y + h) as f32) > y0
    })
}

/// Tabrakan seluruh kereta (kereta luncur dan dua rusa, lebar 40 piksel di
/// tingkat kaki) untuk pemain di posisi (x, y). Gambar kereta jauh lebih
/// lebar daripada kotak tabrakan pemain 16x16, jadi rusa tidak boleh
/// menembus pohon, rumah, atau kado.
pub fn sleigh_hits(x: f32, y: f32) -> bool {
    box_hits(x - 12.0, y + 6.0, x + 28.0, y + 13.9)
}

const SLEIGH_WIDTH: i32 = 44;
const FLAKES: u32 = 70;

impl GameEngine {
    /// Gambar persegi di koordinat lokal sprite. Jika `mirror` true, sprite
    /// dicerminkan secara horizontal supaya Santa menghadap ke kiri.
    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, x0: i32, y0: i32, mirror: bool, dx: i32, dy: i32, w: i32, h: i32, c: Rgba) {
        let px = if mirror { x0 + SLEIGH_WIDTH - dx - w } else { x0 + dx };
        self.draw_rect(px, y0 + dy, w, h, c);
    }

    fn draw_reindeer(&mut self, x0: i32, y0: i32, mirror: bool, ox: i32, lead: bool) {
        // Dua pasang kaki bergantian supaya terlihat berlari.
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
        // Rusa terdepan berhidung merah yang berkedip pelan.
        let nose = if lead && (self.tick / 10) % 2 == 0 { NOSE } else if lead { DARK_RED } else { BLACK };
        self.part(x0, y0, mirror, ox + 11, 4, 1, 1, nose);
        self.part(x0, y0, mirror, ox + 9, 0, 1, 3, ANTLER);
        self.part(x0, y0, mirror, ox + 11, 0, 1, 3, ANTLER);
        self.part(x0, y0, mirror, ox + 8, 1, 1, 1, ANTLER);
        self.part(x0, y0, mirror, ox + 12, 1, 1, 1, ANTLER);
    }

    /// Santa Claus di kereta luncur yang ditarik dua rusa. (x, y) adalah
    /// pojok kiri atas kotak tabrakan pemain 16x16 di layar.
    pub(crate) fn draw_santa_sleigh(&mut self, x: i32, y: i32) {
        let mirror = self.facing_left;
        let x0 = x + 8 - SLEIGH_WIDTH / 2;
        let y0 = y - 4;
        // Pelari kereta dan badan kereta.
        self.part(x0, y0, mirror, 0, 11, 1, 2, GOLD);
        self.part(x0, y0, mirror, 1, 13, 18, 1, GOLD);
        self.part(x0, y0, mirror, 2, 8, 15, 5, RED);
        self.part(x0, y0, mirror, 2, 12, 15, 1, DARK_RED);
        self.part(x0, y0, mirror, 1, 6, 2, 3, RED);
        // Karung hadiah.
        self.part(x0, y0, mirror, 3, 5, 4, 4, LIGHT_BROWN);
        self.part(x0, y0, mirror, 4, 4, 2, 1, BROWN);
        // Santa Claus: topi, wajah, janggut, badan, ikat pinggang.
        self.part(x0, y0, mirror, 8, 1, 5, 2, RED);
        self.part(x0, y0, mirror, 6, 2, 2, 2, WHITE);
        self.part(x0, y0, mirror, 8, 3, 5, 1, WHITE);
        self.part(x0, y0, mirror, 9, 4, 4, 2, SKIN);
        self.part(x0, y0, mirror, 9, 6, 4, 2, WHITE);
        self.part(x0, y0, mirror, 8, 7, 5, 3, RED);
        self.part(x0, y0, mirror, 8, 8, 5, 1, BLACK);
        // Tali kekang menuju rusa.
        self.part(x0, y0, mirror, 15, 9, 4, 1, GOLD);
        self.part(x0, y0, mirror, 29, 9, 3, 1, GOLD);
        self.draw_reindeer(x0, y0, mirror, 18, false);
        self.draw_reindeer(x0, y0, mirror, 31, true);
    }

    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: Rgba) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + r / 2 {
                    self.draw_rect(cx + dx, cy + dy, 1, 1, c);
                }
            }
        }
    }

    /// Pohon Natal skala `s` dengan salju, bola hias berkedip, dan bintang.
    fn draw_tree(&mut self, x: i32, y: i32, s: i32) {
        const DARK: Rgba = [22, 104, 58, 255];
        const LIGHT: Rgba = [38, 146, 78, 255];
        self.draw_rect(x + 6 * s, y + 18 * s, 4 * s, 6 * s, BROWN);
        for row in 0..18 * s {
            let half = (1 + row / s * 7 / 18) * s;
            let color = if (row / (6 * s)) % 2 == 0 { LIGHT } else { DARK };
            self.draw_rect(x + 8 * s - half, y + row, half * 2, 1, color);
            if row % (6 * s) < s {
                self.draw_rect(x + 8 * s - half, y + row, half * 2, 1, WHITE);
            }
        }
        let blink = (self.tick / 12) % 2 == 0;
        let (a, b) = if blink { (RED, GOLD) } else { (GOLD, RED) };
        self.draw_rect(x + 6 * s, y + 8 * s, 2 * s, 2 * s, a);
        self.draw_rect(x + 9 * s, y + 12 * s, 2 * s, 2 * s, b);
        self.draw_rect(x + 5 * s, y + 15 * s, 2 * s, 2 * s, b);
        self.draw_rect(x + 7 * s, y + 5 * s, s, s, a);
        self.draw_rect(x + 7 * s, y - 3 * s, 2 * s, 3 * s, GOLD);
    }

    /// Kado 10x10 dengan pita dan simpul.
    fn draw_gift(&mut self, x: i32, y: i32, color: usize) {
        let (body, ribbon) = GIFT_COLORS[color % GIFT_COLORS.len()];
        self.draw_rect(x, y + 3, 10, 7, body);
        self.draw_rect(x, y + 9, 10, 1, BLACK);
        self.draw_rect(x + 4, y + 3, 2, 7, ribbon);
        self.draw_rect(x, y + 6, 10, 1, ribbon);
        self.draw_rect(x + 2, y + 1, 3, 2, ribbon);
        self.draw_rect(x + 5, y + 1, 3, 2, ribbon);
        self.draw_rect(x + 4, y + 2, 2, 1, BLACK);
    }

    fn draw_snowman(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y + 8, 4, 1, BROWN);
        self.draw_rect(x + 10, y + 8, 4, 1, BROWN);
        self.disc(x + 7, y + 15, 5, WHITE);
        self.disc(x + 7, y + 9, 4, WHITE);
        self.disc(x + 7, y + 3, 3, WHITE);
        self.draw_rect(x + 4, y + 6, 7, 2, RED);
        self.draw_rect(x + 3, y, 9, 1, BLACK);
        self.draw_rect(x + 5, y - 3, 5, 3, BLACK);
        self.draw_rect(x + 5, y + 2, 1, 1, BLACK);
        self.draw_rect(x + 9, y + 2, 1, 1, BLACK);
        self.draw_rect(x + 7, y + 3, 4, 1, ORANGE);
        self.draw_rect(x + 7, y + 10, 1, 1, BLACK);
        self.draw_rect(x + 7, y + 13, 1, 1, BLACK);
    }

    /// Tiang lampu yang menyala hangat dan sedikit berkedip.
    fn draw_lamp(&mut self, x: i32, y: i32) {
        let glow = if (self.tick / 20) % 3 == 0 { [255, 244, 190, 255] } else { [255, 214, 110, 255] };
        self.draw_rect(x + 3, y + 5, 2, 13, BLACK);
        self.draw_rect(x + 1, y + 16, 6, 2, BLACK);
        self.draw_rect(x, y - 1, 8, 1, BLACK);
        self.draw_rect(x + 1, y, 6, 5, glow);
        self.draw_rect(x + 3, y, 2, 5, WHITE);
        self.draw_rect(x, y - 2, 8, 1, WHITE);
    }

    fn draw_cane(&mut self, x: i32, y: i32) {
        for row in 0..9 {
            let c = if (row / 2) % 2 == 0 { RED } else { WHITE };
            self.draw_rect(x, y + 3 + row, 2, 1, c);
        }
        self.draw_rect(x, y + 1, 4, 2, RED);
        self.draw_rect(x + 3, y + 3, 1, 1, WHITE);
    }

    fn draw_mound(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 2, y, 8, 1, WHITE);
        self.draw_rect(x, y + 1, 12, 2, WHITE);
        self.draw_rect(x, y + 3, 12, 1, SHADOW);
    }

    /// Rumah dengan atap tertimbun salju, cerobong berasap, jendela hangat,
    /// pintu berkarangan bunga, dan lampu hias yang berkedip.
    fn draw_house(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 4, y + 26, 56, 26, WALL);
        for plank in 0..6 {
            self.draw_rect(x + 4, y + 30 + plank * 4, 56, 1, [132, 84, 52, 255]);
        }
        // Atap: merah di tepi bawah, selebihnya tertutup salju tebal.
        for row in 0..24 {
            let half = 8 + row * 24 / 23;
            let (left, width) = (x + 32 - half, half * 2);
            let color = if row < 17 { WHITE } else { [168, 48, 48, 255] };
            self.draw_rect(left, y + row, width, 1, color);
            self.draw_rect(left, y + row, 1, 1, SHADOW);
            self.draw_rect(left + width - 1, y + row, 1, 1, SHADOW);
            if row >= 17 {
                for clump in 0..width / 5 {
                    self.draw_rect(left + 2 + clump * 5, y + row, 2, 1, WHITE);
                }
            }
        }
        self.draw_rect(x, y + 24, 64, 3, WHITE);
        self.draw_rect(x, y + 27, 64, 1, SHADOW);
        for icicle in 0..8 {
            self.draw_rect(x + 3 + icicle * 8, y + 28, 1, 2 + icicle % 3, ICE);
        }
        // Cerobong, tutup salju, dan asap yang naik.
        self.draw_rect(x + 44, y + 2, 8, 14, [120, 60, 50, 255]);
        self.draw_rect(x + 43, y + 1, 10, 3, WHITE);
        for puff in 0..3 {
            let rise = ((self.tick / 3 + puff * 8) % 24) as i32;
            let sway = (rise / 6) % 2;
            let size = 2 + rise / 8;
            self.draw_rect(x + 46 + sway + rise / 4, y - rise, size, size, [236, 238, 244, 255]);
        }
        // Jendela bercahaya, pintu, dan karangan bunga.
        for wx in [8, 44] {
            self.draw_rect(x + wx, y + 32, 12, 10, BROWN);
            self.draw_rect(x + wx + 1, y + 33, 10, 8, [255, 214, 110, 255]);
            self.draw_rect(x + wx + 5, y + 33, 1, 8, BROWN);
            self.draw_rect(x + wx + 1, y + 36, 10, 1, BROWN);
            self.draw_rect(x + wx, y + 42, 12, 1, WHITE);
        }
        self.draw_rect(x + 26, y + 36, 12, 16, [92, 52, 32, 255]);
        self.draw_rect(x + 35, y + 44, 1, 2, GOLD);
        self.draw_rect(x + 29, y + 38, 6, 6, [30, 120, 64, 255]);
        self.draw_rect(x + 31, y + 40, 2, 2, [92, 52, 32, 255]);
        self.draw_rect(x + 31, y + 38, 2, 1, RED);
        self.draw_rect(x + 22, y + 50, 20, 2, WHITE);
        self.draw_rect(x + 4, y + 50, 56, 2, WHITE);
        // Lampu hias di tepi atap.
        for i in 0..16 {
            let colors = [RED, GOLD, [60, 180, 90, 255], [90, 150, 240, 255]];
            let c = colors[((i as u32 + self.tick / 10) % 4) as usize];
            self.draw_rect(x + 2 + i * 4, y + 26, 2, 2, c);
        }
    }

    /// Gambar semua isi peta. Benda yang kakinya di belakang pemain digambar
    /// sebelum Santa (`front` = false), yang di depannya sesudah Santa.
    pub(crate) fn draw_scenery(&mut self, camera_x: i32, camera_y: i32, front: bool) {
        let feet = self.player_pos.y as i32 + 14;
        let in_pass = |base: i32| (base > feet) == front;
        let visible = |x: i32, y: i32, w: i32, h: i32| {
            x - camera_x < WIDTH as i32 && x - camera_x + w > 0 && y - camera_y < HEIGHT as i32 && y - camera_y + h > 0
        };
        if !front {
            // Alas tanah selalu di belakang pemain.
            for (x, y) in MOUNDS {
                self.draw_mound(x - camera_x, y - camera_y);
            }
            self.draw_rect(HOUSE.0 + 20 - camera_x, HOUSE.1 + 52 - camera_y, 24, 22, SHADOW);
            self.draw_rect(HOUSE.0 + 22 - camera_x, HOUSE.1 + 52 - camera_y, 20, 22, [240, 246, 252, 255]);
            for (x, y) in CANES {
                self.draw_cane(x - camera_x, y - camera_y);
            }
        }
        for (x, y, s) in TREES {
            if in_pass(y + 24 * s) && visible(x, y - 3 * s, 16 * s, 27 * s) {
                self.draw_tree(x - camera_x, y - camera_y, s);
            }
        }
        if in_pass(HOUSE.1 + 52) && visible(HOUSE.0, HOUSE.1 - 24, 64, 76) {
            self.draw_house(HOUSE.0 - camera_x, HOUSE.1 - camera_y);
        }
        for (x, y, c) in GIFTS {
            if in_pass(y + 10) && visible(x, y, 10, 10) {
                self.draw_gift(x - camera_x, y - camera_y, c);
            }
        }
        for (x, y) in SNOWMEN {
            if in_pass(y + 20) && visible(x, y - 3, 14, 23) {
                self.draw_snowman(x - camera_x, y - camera_y);
            }
        }
        for (x, y) in LAMPS {
            if in_pass(y + 18) && visible(x, y - 2, 8, 20) {
                self.draw_lamp(x - camera_x, y - camera_y);
            }
        }
    }

    /// Salju turun di atas semuanya. Posisi serpihan dihitung dari nomor
    /// urut dan tick, jadi tidak perlu state tambahan dan hasilnya tetap
    /// deterministik untuk tes.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Pemain terhalang jika kotak 16x16 atau seluruh kereta menyentuh dekorasi.
    fn player_blocked(x: f32, y: f32) -> bool {
        [(2.0, 2.0), (13.9, 2.0), (2.0, 13.9), (13.9, 13.9)]
            .iter()
            .any(|&(dx, dy)| solid_at(x + dx, y + dy))
            || sleigh_hits(x, y)
    }

    #[test]
    fn titik_awal_dan_item_vektor_tidak_terhalang() {
        for (x, y) in [(32.0, 112.0), (48.0, 96.0), (96.0, 112.0), (128.0, 128.0), (160.0, 112.0)] {
            assert!(!player_blocked(x, y), "({x}, {y}) terhalang dekorasi");
        }
    }

    #[test]
    fn jalur_menuju_dan_dari_jembatan_bebas() {
        for x in (160..300).step_by(4) {
            for y in (112..=128).step_by(4) {
                assert!(!player_blocked(x as f32, y as f32), "jalur terhalang di ({x}, {y})");
            }
        }
    }

    #[test]
    fn pohon_rumah_dan_kado_menjadi_penghalang() {
        assert!(solid_at(26.0, 40.0), "batang pohon pertama harus padat");
        assert!(solid_at(310.0, 60.0), "badan rumah harus padat");
        assert!(solid_at(310.0, 202.0), "kado harus padat");
        assert!(!solid_at(26.0, 25.0), "tajuk atas pohon boleh dilewati dari belakang");
    }

    #[test]
    fn dekorasi_tidak_jatuh_di_sungai() {
        let river = 192..240;
        let mut points: Vec<i32> = Vec::new();
        points.extend(TREES.iter().map(|t| t.0 + 8 * t.2));
        points.extend(GIFTS.iter().map(|g| g.0 + 5));
        points.extend(SNOWMEN.iter().map(|m| m.0 + 7));
        points.extend(LAMPS.iter().map(|l| l.0 + 4));
        points.extend(CANES.iter().map(|c| c.0 + 1));
        points.extend(MOUNDS.iter().map(|m| m.0 + 6));
        assert!(points.iter().all(|x| !river.contains(x)), "ada dekorasi di atas sungai");
    }

    #[test]
    fn rusa_dan_kereta_tidak_menembus_pohon() {
        // Pohon (150, 166): batangnya x 153..163, y 179..190.
        // Pemain di x=130 hanya berjarak 23 piksel dari batang; kotak 16x16 belum
        // menyentuh, tetapi rusa terdepan (x sampai 158) sudah menyentuh.
        assert!(!solid_at(130.0 + 13.9, 175.0 + 13.9));
        assert!(sleigh_hits(130.0, 175.0), "rusa harus menabrak pohon");
        assert!(!sleigh_hits(100.0, 175.0), "jauh dari pohon tidak boleh menabrak");
    }
}