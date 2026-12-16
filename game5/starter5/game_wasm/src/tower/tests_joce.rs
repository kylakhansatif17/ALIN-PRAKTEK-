use super::*;

// Tes 1: Subruang nol dan pengabaian sampel bukan anggota.
#[test]
fn subruang_nol_mengabaikan_nonanggota() {
    let sampel = [[0.0; 3], [1.0, 2.0, 3.0]];

    assert!(is_subspace_under_samples(
        |v| v == [0.0; 3],
        &sampel,
        &[-2.0, 0.5],
    ));
}

// Tes 2: Himpunan tidak tertutup terhadap penjumlahan.
#[test]
fn penjumlahan_dengan_diri_sendiri_keluar_himpunan() {
    let sampel = [[0.75, 0.0, 0.0]];

    assert!(!is_subspace_under_samples(
        |v| v[0].abs() <= 1.0,
        &sampel,
        &[1.0],
    ));
}

// Tes 3: Himpunan tidak tertutup terhadap perkalian skalar pecahan.
#[test]
fn skalar_pecahan_keluar_dari_bilangan_bulat() {
    let sampel = [[1.0, 0.0, 0.0]];

    assert!(!is_subspace_under_samples(
        |v| v[0].fract() == 0.0,
        &sampel,
        &[2.0, 0.5],
    ));
}

// Tes 4: Gram-Schmidt menghasilkan basis dengan arah yang tepat.
#[test]
fn gram_schmidt_menghasilkan_arah_yang_tepat() {
    let basis = gram_schmidt_3d(
        [1.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 4.0, 5.0],
    ).unwrap();

    // Nilai 1 dibagi akar 2.
    let s = std::f64::consts::FRAC_1_SQRT_2;

    // Basis ortonormal berdasarkan perhitungan manual.
    let acuan = [
        [s, s, 0.0],
        [s, -s, 0.0],
        [0.0, 0.0, 1.0],
    ];

    // Memeriksa panjang dan arah setiap vektor basis.
    for (e, arah) in basis.iter().zip(acuan) {
        assert!((norm(*e) - 1.0).abs() <= EPS);
        assert!((dot(*e, arah).abs() - 1.0).abs() <= EPS);
    }
}

// Tes 5: Memeriksa batas toleransi residu vektor kedua.
#[test]
fn gram_schmidt_memeriksa_batas_residu_kedua() {
    let a = [1.0, 0.0, 0.0];
    let c = [0.0, 0.0, 1.0];

    // Residu sama dengan EPS harus ditolak.
    assert!(gram_schmidt_3d(
        a, [2.0, EPS, 0.0], c
    ).is_none());

    // Residu lebih besar dari EPS harus diterima.
    assert!(gram_schmidt_3d(
        a, [2.0, 2.0 * EPS, 0.0], c
    ).is_some());
}