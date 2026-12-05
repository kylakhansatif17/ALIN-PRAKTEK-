mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Zona Angin
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Opsi 1: vektor gaya angin w = (wx, wy) yang dijumlahkan ke kecepatan pemain.
const WIND: Vec2 = Vec2 { x: 0.6, y: 0.0 };

// Opsi 2: Trainer patroli bolak-balik antara dua titik p1 dan p2.
const PATROL_P1: Vec2 = Vec2 { x: 176.0, y: 96.0 };
const PATROL_P2: Vec2 = Vec2 { x: 112.0, y: 96.0 };
const PATROL_SPEED: f32 = 0.5;

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    spotted_count: u32,
    patrol_to_p2: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: PATROL_P1,
            trainer_dir: PATROL_P2.sub(PATROL_P1).normalize(),
            spotted: false,
            spotted_count: 0,
            patrol_to_p2: true,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn spotted_count(&self) -> u32 {
        self.spotted_count
    }

    // Memuat jumlah deteksi yang sebelumnya tersimpan di database.
    pub fn load_spotted_count(&mut self, saved_count: u32) {
        self.spotted_count = saved_count;
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
            if tile == 3 {
                // Opsi 1: penjumlahan vektor u + w pada zona angin.
                self.player_vel = self.player_vel.add(WIND);
            }
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;

        self.patrol_trainer();

        let now_spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
        if now_spotted && !self.spotted {
            self.spotted_count += 1;
        }
        self.spotted = now_spotted;
        self.render();
    }

    // Opsi 2: gerakkan Trainer menuju titik target, arah hadap = normalize(target - posisi).
    fn patrol_trainer(&mut self) {
        let target = if self.patrol_to_p2 { PATROL_P2 } else { PATROL_P1 };
        let to_target = target.sub(self.trainer_pos);
        if to_target.norm() <= PATROL_SPEED {
            // Sampai di titik tujuan: tempel ke titik itu, lalu berbalik arah.
            self.trainer_pos = target;
            self.patrol_to_p2 = !self.patrol_to_p2;
            let next_target = if self.patrol_to_p2 { PATROL_P2 } else { PATROL_P1 };
            self.trainer_dir = next_target.sub(self.trainer_pos).normalize();
        } else {
            self.trainer_dir = to_target.normalize();
            self.trainer_pos = self.trainer_pos.add(self.trainer_dir.scale(PATROL_SPEED));
        }
    }

    // Opsi 4: gambar garis dari titik awal sepanjang vektor v langsung di framebuffer.
    fn draw_vector(&mut self, from: Vec2, v: Vec2, rgba: [u8; 4]) {
        let steps = v.norm().ceil() as i32;
        if steps == 0 {
            return;
        }
        let unit = v.scale(1.0 / steps as f32);
        for i in 0..=steps {
            let p = from.add(unit.scale(i as f32));
            self.draw_rect(p.x as i32, p.y as i32, 1, 1, rgba);
        }
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [240, 205, 95, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );

        // Opsi 4: visualisasi vektor arah hadap Trainer (kuning) dan kecepatan pemain (biru).
        let trainer_center = Vec2::new(self.trainer_pos.x + 8.0, self.trainer_pos.y + 8.0);
        self.draw_vector(trainer_center, self.trainer_dir.scale(14.0), [255, 235, 120, 255]);
        let player_center = Vec2::new(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        self.draw_vector(player_center, self.player_vel.scale(6.0), [40, 40, 220, 255]);
    }
}

#[cfg(test)]
mod tests_spotted {
    use super::*;

    #[test]
    fn deteksi_berkelanjutan_dihitung_satu_kali() {
        let mut e = GameEngine::new(150.0, 96.0); // di depan Trainer, jarak 26 px
        for _ in 0..5 {
            e.update();
        }
        assert_eq!(e.spotted_count(), 1);
    }

    #[test]
    fn di_luar_jangkauan_tidak_dihitung() {
        let mut e = GameEngine::new(20.0, 20.0);
        e.update();
        assert_eq!(e.spotted_count(), 0);
    }
}

#[cfg(test)]
mod tests_modifikasi {
    use super::*;

    #[test]
    fn patroli_bolak_balik_dan_arah_satuan() {
        let mut e = GameEngine::new(20.0, 20.0);
        let mut pernah_ke_p2 = false;
        let mut pernah_balik = false;
        for _ in 0..400 {
            e.update();
            assert!((e.trainer_dir.norm() - 1.0).abs() < 1e-4);
            assert!(e.trainer_pos.x >= PATROL_P2.x - 1e-3 && e.trainer_pos.x <= PATROL_P1.x + 1e-3);
            assert!(!e.hits_wall(e.trainer_pos.x, e.trainer_pos.y));
            if (e.trainer_pos.x - PATROL_P2.x).abs() < 1e-3 {
                pernah_ke_p2 = true;
            }
            if pernah_ke_p2 && e.trainer_dir.x > 0.0 {
                pernah_balik = true;
            }
        }
        assert!(pernah_ke_p2 && pernah_balik);
    }

    #[test]
    fn zona_angin_menambah_kecepatan_ke_kanan() {
        // Tile angin: baris 8, kolom 6..10 -> x 96..175, y 128..143
        let mut e = GameEngine::new(100.0, 128.0);
        e.update();
        assert!((e.player_vel.x - WIND.x).abs() < 1e-4);
        assert!(e.player_vel.y.abs() < 1e-4);
        assert!(e.get_pos_x() > 100.0);
    }

    #[test]
    fn di_luar_zona_angin_diam_tanpa_input() {
        let mut e = GameEngine::new(32.0, 112.0);
        e.update();
        assert_eq!(e.player_vel, Vec2::new(0.0, 0.0));
    }
}
