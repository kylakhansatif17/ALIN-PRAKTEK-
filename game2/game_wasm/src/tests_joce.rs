use super::*;

#[test]
fn pasangan_a_b_ditolak_dan_basis_tidak_valid() {
    let mut game = GameEngine::new(
        BRIDGE_LANDING_X,
        BRIDGE_Y,
        None,
    );
    game.load_inventory(&[0, 1]);

    // Pastikan pemain dekat jembatan dan sudah memiliki A serta B.
    assert!(game.near_bridge());
    assert_eq!(game.inventory_mask(), 0b0011);

    // A dan B bergantung linear, sehingga bukan basis R².
    assert!(!game.basis_is_valid(0, 1));
    assert!(!game.try_open_bridge(0, 1, 1.0, 1.0));
    assert!(!game.bridge_open());
}

#[test]
fn koefisien_pada_batas_toleransi_diterima() {
    for c1 in [3.0_f32 - 1e-4, 3.0_f32 + 1e-4] {
        let mut game =
            GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
        game.load_inventory(&[2, 3]);

        assert!(game.near_bridge());
        assert!(game.basis_is_valid(2, 3));

        // Periksa selisih aktual setelah pembulatan f32.
        assert!((c1 - 3.0).abs() <= 1e-4);
        assert!(game.try_open_bridge(2, 3, c1, 1.0));
        assert!(game.bridge_open());
    }
}

#[test]
fn koefisien_di_luar_toleransi_ditolak() {
    let percobaan = [
        (3.0_f32 - 2e-4, 1.0_f32),
        (3.0_f32 + 2e-4, 1.0_f32),
        (3.0_f32, 1.0_f32 - 2e-4),
        (3.0_f32, 1.0_f32 + 2e-4),
    ];

    for (c1, c2) in percobaan {
        let mut game =
            GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
        game.load_inventory(&[2, 3]);

        assert!(game.near_bridge());
        assert!(game.basis_is_valid(2, 3));
        assert!(!game.try_open_bridge(2, 3, c1, c2));
        assert!(!game.bridge_open());
    }
}

#[test]
fn item_belum_dipungut_ditolak() {
    // Inventori kosong, hanya C, atau hanya D.
    for ids in [vec![], vec![2], vec![3]] {
        let mut game =
            GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
        game.load_inventory(&ids);

        assert!(game.near_bridge());
        assert!(!game.basis_is_valid(2, 3));

        // Koordinat benar, tetapi pasangan item belum lengkap.
        assert!(!game.try_open_bridge(2, 3, 3.0, 1.0));
        assert!(!game.bridge_open());

        // Setelah kedua item dimiliki, jawaban yang sama diterima.
        game.load_inventory(&[2, 3]);
        assert!(game.basis_is_valid(2, 3));
        assert!(game.try_open_bridge(2, 3, 3.0, 1.0));
        assert!(game.bridge_open());
    }
}

#[test]
fn item_sama_dipilih_dua_kali_ditolak() {
    // C dipilih dua kali, lalu D dipilih dua kali.
    for id in [2_u8, 3_u8] {
        let mut game =
            GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
        game.load_inventory(&[2, 3]);

        assert!(game.near_bridge());
        assert!(!game.basis_is_valid(id, id));
        assert!(!game.try_open_bridge(id, id, 3.0, 1.0));
        assert!(!game.bridge_open());
    }
}

#[test]
fn urutan_d_c_memerlukan_koordinat_1_3() {
    let mut game =
        GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
    game.load_inventory(&[2, 3]);

    assert!(game.near_bridge());

    // ID 3 = D, ID 2 = C. Urutan basis sekarang D lalu C.
    assert!(game.basis_is_valid(3, 2));

    // Koordinat untuk urutan C–D tidak berlaku pada urutan D–C.
    assert!(!game.try_open_bridge(3, 2, 3.0, 1.0));
    assert!(!game.bridge_open());

    // Dalam urutan D–C, koordinat yang benar adalah (1, 3).
    assert!(game.try_open_bridge(3, 2, 1.0, 3.0));
    assert!(game.bridge_open());
}

#[test]
fn jauh_dari_jembatan_tetap_tertutup() {
    let mut game = GameEngine::new(32.0, 112.0, None);
    game.load_inventory(&[2, 3]);

    assert!(!game.near_bridge());
    assert!(game.basis_is_valid(2, 3));

    // Basis dan koordinat benar, tetapi pemain terlalu jauh.
    assert!(!game.try_open_bridge(2, 3, 3.0, 1.0));
    assert!(!game.bridge_open());
}

#[test]
fn jawaban_salah_membuat_jembatan_tetap_tertutup() {
    let mut game =
        GameEngine::new(BRIDGE_LANDING_X, BRIDGE_Y, None);
    game.load_inventory(&[2, 3]);

    assert!(game.near_bridge());
    assert!(game.basis_is_valid(2, 3));

    // Pemain sudah dekat dan memiliki basis valid,
    // tetapi koordinat (0, 0) tidak menghasilkan target (4, 2).
    assert!(!game.try_open_bridge(2, 3, 0.0, 0.0));
    assert!(!game.bridge_open());
}