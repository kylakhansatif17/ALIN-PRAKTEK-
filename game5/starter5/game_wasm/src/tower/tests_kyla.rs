use super::*;

// Tes 1: A v = v[0] * kolom pertama + v[1] * kolom kedua.
#[test]
fn transformasi_linear_memakai_kolom_matriks() {
    // A = [[2, 1], [1, 2]], jadi kolomnya (2, 1) dan (1, 2).
    let hasil = apply_linear_transform([2.0, 1.0], [1.0, 2.0], [2.0, -1.0]);
    assert!((hasil[0] - 3.0).abs() <= EPS && hasil[1].abs() <= EPS, "{hasil:?}");
    // Vektor nol selalu menjadi vektor nol.
    assert_eq!(apply_linear_transform([2.0, 1.0], [1.0, 2.0], [0.0, 0.0]), [0.0, 0.0]);
    // Kolom identitas tidak mengubah vektor.
    assert_eq!(apply_linear_transform([1.0, 0.0], [0.0, 1.0], [4.0, -7.0]), [4.0, -7.0]);
}

// Tes 2: pasangan nilai eigen dan vektor eigen yang benar diterima, termasuk kelipatannya.
#[test]
fn vektor_eigen_yang_benar_diterima() {
    let a = [[4.0, 1.0], [2.0, 3.0]];
    assert!(verify_eigenvector(a, 2.0, [1.0, -2.0], EPS));
    assert!(verify_eigenvector(a, 5.0, [1.0, 1.0], EPS));
    // Kelipatan skalar tak nol, termasuk yang negatif, tetap vektor eigen.
    assert!(verify_eigenvector(a, 2.0, [-3.0, 6.0], EPS));
}

// Tes 3: pasangan yang salah, vektor nol, dan masukan tidak sah ditolak.
#[test]
fn vektor_eigen_yang_salah_ditolak() {
    let a = [[4.0, 1.0], [2.0, 3.0]];
    // Vektor milik lambda 2 tidak cocok dengan lambda 5.
    assert!(!verify_eigenvector(a, 5.0, [1.0, -2.0], EPS));
    // Vektor nol bukan vektor eigen.
    assert!(!verify_eigenvector(a, 2.0, [0.0, 0.0], EPS));
    // Toleransi negatif dan nilai tak hingga ditolak.
    assert!(!verify_eigenvector(a, 2.0, [1.0, -2.0], -1.0));
    assert!(!verify_eigenvector(a, f64::INFINITY, [1.0, -2.0], EPS));
}