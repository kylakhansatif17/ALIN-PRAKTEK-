use super::*;

#[test]
fn nilai_eigen_matriks_simetris() {
    let (kecil, besar) = eigenvalues_2x2([[5.0, 2.0], [2.0, 2.0]]).unwrap();
    assert!((kecil - 1.0).abs() <= EPS && (besar - 6.0).abs() <= EPS);
    assert!(eigenvalues_2x2([[0.0, -1.0], [1.0, 0.0]]).is_none());
}

#[test]
fn ruang_eigen_memenuhi_av_sama_dengan_lambda_v() {
    let a = [[5.0, 2.0], [2.0, 2.0]];
    for lambda in [1.0, 6.0] {
        let [x, y] = eigenspace_basis_2x2(a, lambda).unwrap();
        assert!(x.abs() > EPS || y.abs() > EPS);
        assert!((a[0][0] * x + a[0][1] * y - lambda * x).abs() <= EPS);
        assert!((a[1][0] * x + a[1][1] * y - lambda * y).abs() <= EPS);
    }
    assert!(eigenspace_basis_2x2(a, 3.0).is_none());
}