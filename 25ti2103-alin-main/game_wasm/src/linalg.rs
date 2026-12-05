use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    /// TUGAS 1 (Bab 3.2): Hitung hasil kali titik `u . v`.
    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// TUGAS 2 (Bab 3.2): Hitung norma Euclidean (panjang vektor) `||v||`.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// TUGAS 3 (Bab 3.2): Normalisasi vektor (kembalikan `(0, 0)` jika normanya kurang dari `1e-6`).
    pub fn normalize(self) -> Vec2 {
        let length = self.norm();
        if length < 1e-6 {
            return Vec2::new(0.0, 0.0);
        }
        self.scale(1.0 / length)
    }

    /// TUGAS 4 (Bab 3.3): Proyeksikan vektor `u` (`self`) secara ortogonal pada vektor `a`.
    /// Rumus `proj_a(u) = ((u . a) / (a . a)) * a`
    /// Kembalikan `(0, 0)` jika `a . a` kurang dari `1e-12` untuk menghindari pembagian dengan nol.
    pub fn project_onto(self, a: Vec2) -> Vec2 {
        let length_squared = a.dot(a);
        if length_squared < 1e-12 {
            return Vec2::new(0.0, 0.0);
        }
        a.scale(self.dot(a) / length_squared)
    }

    /// TUGAS 5 (Bab 3.3): Hitung kecepatan luncur dengan mengurangi komponen yang sejajar dengan vektor normal dinding.
    /// Rumus `v_slide = v - proj_normal(v)`
    pub fn slide_along_wall(self, wall_normal: Vec2) -> Vec2 {
        // kecepatan dikurangi bagian yang mengarah ke dinding
        self.sub(self.project_onto(wall_normal))
    }

}

/// TUGAS 6 (Bab 3.2): Deteksi pemain dalam jangkauan dan sudut pandang Trainer.
/// Kembalikan `true` jika jarak ke pemain tidak melebihi `range` dan sudut antara arah
/// hadap Trainer dan arah ke pemain tidak melebihi `fov_degrees / 2`.
pub fn trainer_can_see(
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    player_pos: Vec2,
    range: f32,
    fov_degrees: f32,
) -> bool {
    let to_player = player_pos.sub(trainer_pos); // panah Trainer -> pemain
    let distance = to_player.norm();
    if distance > range {
        return false; // terlalu jauh
    }
    if distance < 1e-6 {
        return true; // posisinya berimpit
    }
    let cos_theta = trainer_dir.normalize().dot(to_player.normalize());
    let cos_limit = (fov_degrees * 0.5 * PI / 180.0).cos();
    cos_theta >= cos_limit // sudut makin kecil, cos makin besar
}

// ==========================================
// UJI UNIT (Jalankan cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_and_norm() {
        let u = Vec2::new(3.0, 4.0);
        let v = Vec2::new(-4.0, 3.0);
        assert!((u.norm() - 5.0).abs() < 1e-4);
        assert!(u.dot(v).abs() < 1e-4); // Ortogonal
        assert_eq!(Vec2::new(0.0, 0.0).normalize(), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_projection_and_slide() {
        let vel = Vec2::new(2.0, 3.0);
        let wall_normal = Vec2::new(1.0, 0.0);
        let proj = vel.project_onto(wall_normal);
        assert!((proj.x - 2.0).abs() < 1e-4 && proj.y.abs() < 1e-4);

        let slide = vel.slide_along_wall(wall_normal);
        assert!(slide.x.abs() < 1e-4 && (slide.y - 3.0).abs() < 1e-4);
        assert_eq!(vel.project_onto(Vec2::new(0.0, 0.0)), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_trainer_los() {
        let t_pos = Vec2::new(100.0, 100.0);
        let t_dir = Vec2::new(-1.0, 0.0); // Menghadap kiri
        assert!(trainer_can_see(t_pos, t_dir, Vec2::new(60.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(140.0, 100.0), 70.0, 60.0)); // Di belakang
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(20.0, 100.0), 70.0, 60.0)); // Terlalu jauh
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(100.0, 60.0), 70.0, 60.0)); // Di luar FOV
    }
}

#[cfg(test)]
mod tests_anin {
    use super::*;

    #[test]
    fn norm_3_4() {
        assert!((Vec2::new(3.0, 4.0).norm() - 5.0).abs() < 1e-4);
    }

    #[test]
    fn norm_nol() {
        assert_eq!(Vec2::new(0.0, 0.0).norm(), 0.0);
    }

    #[test]
    fn dot_biasa() {
        let hasil = Vec2::new(1.0, 2.0).dot(Vec2::new(3.0, 4.0));
        assert!((hasil - 11.0).abs() < 1e-4);
    }

    #[test]
    fn normalize_3_4() {
        let n = Vec2::new(3.0, 4.0).normalize();
        assert!((n.x - 0.6).abs() < 1e-4 && (n.y - 0.8).abs() < 1e-4);
    }

    #[test]
    fn jarak_batas_72() {
        let t = Vec2::new(100.0, 100.0);
        let kiri = Vec2::new(-1.0, 0.0);
        assert!(trainer_can_see(t, kiri, Vec2::new(28.0, 100.0), 72.0, 60.0));
        assert!(!trainer_can_see(t, kiri, Vec2::new(27.9, 100.0), 72.0, 60.0));
    }

    #[test]
    fn sudut_batas_fov() {
        let t = Vec2::new(100.0, 100.0);
        let kiri = Vec2::new(-1.0, 0.0);
        let di_sudut = |derajat: f32| {
            let a = derajat.to_radians();
            Vec2::new(100.0 - 50.0 * a.cos(), 100.0 + 50.0 * a.sin())
        };
        assert!(trainer_can_see(t, kiri, di_sudut(29.0), 72.0, 60.0));
        assert!(!trainer_can_see(t, kiri, di_sudut(31.0), 72.0, 60.0));
    }
}

#[cfg(test)]
mod tests_joce {
    use super::*;

    #[test]
    fn normalize_menjaga_arah_dan_panjang_satuan() {
        let v = Vec2::new(-6.0, 8.0);
        let n = v.normalize();
        assert!((n.x + 0.6).abs() < 1e-6);
        assert!((n.y - 0.8).abs() < 1e-6);
        assert!((n.norm() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn normalize_guard_nol_dan_batas_toleransi() {
        let zero = Vec2::new(0.0, 0.0);
        assert_eq!(zero.normalize(), zero);
        assert_eq!(Vec2::new(0.5e-6, 0.0).normalize(), zero);
        assert!((Vec2::new(1e-6, 0.0).normalize().x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn proyeksi_pada_vektor_miring_non_unit() {
        let v = Vec2::new(2.0, 3.0);
        let a = Vec2::new(2.0, 2.0);
        let p = v.project_onto(a);
        assert!((p.x - 2.5).abs() < 1e-6);
        assert!((p.y - 2.5).abs() < 1e-6);
        assert!(v.sub(p).dot(a).abs() < 1e-6);
        assert_eq!(v.project_onto(a.scale(3.0)), p);
    }

    #[test]
    fn proyeksi_guard_nol_dan_batas_toleransi() {
        let v = Vec2::new(2.0, 3.0);
        let zero = Vec2::new(0.0, 0.0);
        assert_eq!(v.project_onto(zero), zero);
        assert_eq!(v.project_onto(Vec2::new(0.5e-6, 0.0)), zero);
        let p = v.project_onto(Vec2::new(1e-6, 0.0));
        assert!((p.x - 2.0).abs() < 1e-5);
        assert_eq!(p.y, 0.0);
    }
}

#[cfg(test)]
mod tests_killa {
    use super::*;

    #[test]
    fn slide_menghapus_komponen_normal() {
        let s = Vec2::new(3.0, -4.0).slide_along_wall(Vec2::new(0.0, 1.0));
        assert!((s.x - 3.0).abs() < 1e-4 && s.y.abs() < 1e-4);
        // normal bukan vektor satuan
        let s = Vec2::new(2.0, 3.0).slide_along_wall(Vec2::new(5.0, 0.0));
        assert!(s.x.abs() < 1e-4 && (s.y - 3.0).abs() < 1e-4);
        // normal nol: kecepatan tetap
        let v = Vec2::new(2.0, 3.0);
        assert_eq!(v.slide_along_wall(Vec2::new(0.0, 0.0)), v);
    }

    #[test]
    fn trainer_batas_jarak_dan_sudut() {
        let t = Vec2::new(0.0, 0.0);
        let d = Vec2::new(1.0, 0.0);
        assert!(trainer_can_see(t, d, Vec2::new(72.0, 0.0), 72.0, 60.0));
        assert!(!trainer_can_see(t, d, Vec2::new(72.1, 0.0), 72.0, 60.0));
        let titik = |derajat: f32| {
            let r = derajat.to_radians();
            Vec2::new(50.0 * r.cos(), 50.0 * r.sin())
        };
        assert!(trainer_can_see(t, d, titik(29.0), 72.0, 60.0));
        assert!(!trainer_can_see(t, d, titik(31.0), 72.0, 60.0));
        assert!(trainer_can_see(t, d, t, 72.0, 60.0));
    }
}

#[cfg(test)]
mod tests_review_joce {
    use super::*;

    #[test]
    fn trainer_tepat_30_derajat_kedua_sisi() {
        // FOV 60 derajat mencakup batas -30 dan +30 derajat.
        for pos in [Vec2::new(0.0, 0.0), Vec2::new(176.0, 96.0)] {
            for facing in [-1.0_f32, 1.0_f32] {
                let dir = Vec2::new(facing, 0.0);
                for degrees in [-30.0_f32, 30.0_f32] {
                    let angle = degrees.to_radians();
                    let player = pos.add(Vec2::new(
                        facing * 50.0 * angle.cos(),
                        50.0 * angle.sin(),
                    ));
                    assert!(trainer_can_see(pos, dir, player, 72.0, 60.0),
                        "pos={pos:?}, facing={facing}, degrees={degrees}");
                }
            }
        }
    }

    #[test]
    fn trainer_sedikit_di_luar_30_derajat_tidak_terdeteksi() {
        let pos = Vec2::new(176.0, 96.0);
        let dir = Vec2::new(-1.0, 0.0);
        for degrees in [-30.01_f32, 30.01_f32] {
            let angle = degrees.to_radians();
            let player = pos.add(Vec2::new(-50.0 * angle.cos(), 50.0 * angle.sin()));
            assert!(!trainer_can_see(pos, dir, player, 72.0, 60.0));
        }
    }
}
