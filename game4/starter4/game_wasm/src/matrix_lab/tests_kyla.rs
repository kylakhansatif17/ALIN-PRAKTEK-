use super::*;

// Tes 1: rank dan nulitas untuk tiga bentuk matriks.
#[test]
fn rank_dan_nulitas_jumlahnya_sama_dengan_banyak_kolom() {
    let kasus = [
        // Matriks identitas 3 x 3: rank penuh, tidak ada variabel bebas.
        (
            Matrix::new(3, 3, vec![1., 0., 0., 0., 1., 0., 0., 0., 1.]),
            (3, 0),
        ),
        // Baris kedua kelipatan baris pertama: rank 1, dua kolom bebas.
        (Matrix::new(2, 3, vec![1., 2., 3., 2., 4., 6.]), (1, 2)),
        // Dua baris bebas linear pada matriks persegi panjang.
        (Matrix::new(2, 3, vec![1., 0., 1., 0., 1., 1.]), (2, 1)),
    ];
    for (a, diharapkan) in kasus {
        let (rank, nulitas) = a.rank_and_nullity();
        assert_eq!((rank, nulitas), diharapkan);
        assert_eq!(rank + nulitas, a.cols);
    }
}

// Tes 2: perkalian matriks persegi panjang dihitung baris kali kolom.
#[test]
fn perkalian_ukuran_cocok_menghasilkan_entri_yang_benar() {
    let a = Matrix::new(2, 3, vec![1., 2., 3., 4., 5., 6.]);
    let b = Matrix::new(3, 2, vec![7., 8., 9., 10., 11., 12.]);
    let hasil = a.multiply(&b).unwrap();
    assert_eq!((hasil.rows, hasil.cols), (2, 2));
    // Entri [1,1] = 1*7 + 2*9 + 3*11 = 58, dan seterusnya.
    for (x, y) in hasil.data.iter().zip([58., 64., 139., 154.]) {
        assert!((x - y).abs() <= EPS, "{x} berbeda dari {y}");
    }
}

// Tes 3: ukuran tidak cocok ditolak, dan matriks identitas tidak mengubah apa pun.
#[test]
fn perkalian_ukuran_tidak_cocok_ditolak_dan_identitas_netral() {
    let a = Matrix::new(2, 3, vec![1., 2., 3., 4., 5., 6.]);
    // Kolom A (3) tidak sama dengan baris A (2).
    assert!(a.multiply(&a).is_none());
    let identitas = Matrix::new(3, 3, vec![1., 0., 0., 0., 1., 0., 0., 0., 1.]);
    assert_eq!(a.multiply(&identitas).unwrap(), a);
}

