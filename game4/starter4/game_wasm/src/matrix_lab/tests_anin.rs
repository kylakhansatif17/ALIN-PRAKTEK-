use super::*;

#[test]
fn invers_dan_determinan_3x3() {
    let a = Matrix::new(3, 3, vec![2., 1., 0., 0., 1., 0., 0., 0., 4.]);
    assert!((a.det_obe().unwrap() - 8.0).abs() <= EPS);
    let inv = a.inverse_gauss_jordan().unwrap();
    let expected = [0.5, -0.5, 0., 0., 1., 0., 0., 0., 0.25];
    for (&got, want) in inv.data.iter().zip(expected) {
        assert!((got - want).abs() <= EPS, "{got} != {want}");
    }
}

#[test]
fn matriks_singular_dan_tidak_persegi() {
    let singular = Matrix::new(2, 2, vec![1., 2., 2., 4.]);
    assert_eq!(singular.det_obe(), Some(0.0));
    assert!(singular.inverse_gauss_jordan().is_none());
    let persegi_panjang = Matrix::new(2, 3, vec![1.; 6]);
    assert!(persegi_panjang.det_obe().is_none());
    assert!(persegi_panjang.inverse_gauss_jordan().is_none());
}