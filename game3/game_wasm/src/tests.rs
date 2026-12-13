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

#[test]
fn setiap_kolom_cuaca_menghasilkan_distribusi_berjumlah_satu() {
    for cuaca_awal in 0..=2 {
        let mut game = Game::new(12345, cuaca_awal, vec![]);

        game.advance_weather();

        let peluang = game.weather_probabilities;
        let jumlah: f64 = peluang.iter().sum();

        assert!(
            (jumlah - 1.0).abs() < 1e-12,
            "Jumlah peluang dari cuaca {} adalah {}",
            cuaca_awal,
            jumlah
        );

        for nilai in peluang {
            assert!(
                (0.0..=1.0).contains(&nilai),
                "Peluang tidak valid: {}",
                nilai
            );
        }
    }
}

#[test]
fn seed_sama_menghasilkan_urutan_cuaca_yang_sama() {
    let mut game_a = Game::new(12345, 0, vec![]);
    let mut game_b = Game::new(12345, 0, vec![]);

    for langkah in 1..=100 {
        let cuaca_a = game_a.advance_weather();
        let cuaca_b = game_b.advance_weather();

        assert_eq!(
            cuaca_a,
            cuaca_b,
            "Urutan cuaca berbeda pada pembaruan ke-{}",
            langkah
        );
    }
}

#[test]
fn cuaca_selalu_valid_selama_seratus_pembaruan() {
    let mut game = Game::new(12345, 0, vec![]);

    for langkah in 1..=100 {
        let cuaca = game.advance_weather();

        assert!(
            (0..=2).contains(&cuaca),
            "Cuaca tidak valid pada pembaruan ke-{}: {}",
            langkah,
            cuaca
        );
    }
}