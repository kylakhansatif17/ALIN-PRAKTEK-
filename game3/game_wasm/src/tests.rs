// Tes tambahan untuk mekanik game Bab 5.
// Pengujian peluang lawan dan cuaca ditambahkan bertahap.

use crate::Game;

#[test]
fn peluang_stasioner_lawan_sesuai_dan_berjumlah_satu() {
    let game = Game::new(12345, 0, vec![]);
    let peluang = game.stationary_probabilities();
    let toleransi = 1e-12;

    assert_eq!(peluang.len(), 2);
    assert!((peluang[0] - 0.6).abs() < toleransi);
    assert!((peluang[1] - 0.4).abs() < toleransi);

    let jumlah: f64 = peluang.iter().sum();
    assert!((jumlah - 1.0).abs() < toleransi);
}

#[test]
fn pembaruan_cuaca_dari_cerah_memakai_kolom_yang_sesuai() {
    let mut game = Game::new(12345, 0, vec![]);

    game.advance_weather();

    let peluang = game.weather_probabilities;
    let toleransi = 1e-12;

    assert!((peluang[0] - 0.70).abs() < toleransi);
    assert!((peluang[1] - 0.25).abs() < toleransi);
    assert!((peluang[2] - 0.05).abs() < toleransi);
}