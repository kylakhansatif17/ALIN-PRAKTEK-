use super::*;

// Tes 1: SPL nonhomogen dengan solusi unik berupa pecahan.
#[test]
fn spl_non_homogen_solusi_unik() {
    // 2x + y = 4
    // 2x - y = 2
    let a = Matrix::new(2, 2, vec![2.0, 1.0, 2.0, -1.0]);
    let b = [4.0, 2.0];

    let hasil = solve_spl_non_homogen(&a, &b);

    match hasil {
        NonHomogenSolution::Unique(solusi) => {
            assert_eq!(solusi.len(), 2);
            assert!((solusi[0] - 1.5).abs() <= EPS);
            assert!((solusi[1] - 1.0).abs() <= EPS);
        }
        _ => panic!("Seharusnya menghasilkan solusi unik"),
    }
}

// Tes 2: SPL nonhomogen dengan solusi tak hingga.
#[test]
fn spl_non_homogen_solusi_tak_hingga() {
    // x + 2y = 5
    // 2x + 4y = 10
    let a = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]);
    let b = [5.0, 10.0];

    let hasil = solve_spl_non_homogen(&a, &b);

    assert_eq!(hasil, NonHomogenSolution::Infinite);
}

// Tes 3: SPL nonhomogen yang tidak memiliki solusi.
#[test]
fn spl_non_homogen_tidak_konsisten() {
    // x + 2y = 5
    // 2x + 4y = 12
    let a = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]);
    let b = [5.0, 12.0];

    let hasil = solve_spl_non_homogen(&a, &b);

    assert_eq!(hasil, NonHomogenSolution::Inconsistent);
}

// Tes 4: SPL homogen yang hanya memiliki solusi trivial.
#[test]
fn spl_homogen_solusi_trivial() {
    // Matriks identitas 3 x 3.
    let a = Matrix::new(
        3,
        3,
        vec![
            1.0, 0.0, 0.0,
            0.0, 1.0, 0.0,
            0.0, 0.0, 1.0,
        ],
    );

    let hasil = solve_spl_homogen(&a);

    assert_eq!(hasil, HomogenSolution::TrivialOnly);
}

// Tes 5: SPL homogen dengan lebih dari satu variabel bebas.
#[test]
fn spl_homogen_solusi_non_trivial() {
    // x + 2y + 3z = 0
    // 2x + 4y + 6z = 0
    let a = Matrix::new(
        2,
        3,
        vec![
            1.0, 2.0, 3.0,
            2.0, 4.0, 6.0,
        ],
    );

    let hasil = solve_spl_homogen(&a);

    match hasil {
        HomogenSolution::NonTrivial(solusi) => {
            // Memeriksa panjang vektor solusi.
            assert_eq!(solusi.len(), 3);

            // Memastikan solusi bukan vektor nol.
            assert!(solusi.iter().any(|x| x.abs() > EPS));

            // Memastikan hasil perkalian A dengan solusi adalah nol.
            for i in 0..a.rows {
                let mut jumlah = 0.0;

                for j in 0..a.cols {
                    jumlah += a.get(i, j) * solusi[j];
                }

                assert!(jumlah.abs() <= EPS);
            }
        }
        _ => panic!("Seharusnya menghasilkan solusi nontrivial"),
    }
}