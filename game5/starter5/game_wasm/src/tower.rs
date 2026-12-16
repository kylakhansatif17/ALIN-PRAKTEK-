pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

fn trace_2x2(a: Mat2) -> f64 {
    a[0][0] + a[1][1]
}

fn det_2x2(a: Mat2) -> f64 {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}

// Menghitung hasil kali titik dua vektor tiga dimensi.
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// Menghitung panjang atau norma vektor tiga dimensi.
fn norm(v: Vec3) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

// Mengalikan setiap komponen vektor dengan skalar.
fn scale(v: Vec3, k: f64) -> Vec3 {
    [
        v[0] * k,
        v[1] * k,
        v[2] * k,
    ]
}

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    // Memeriksa keberadaan vektor nol dan validitas skalar.
    if !in_set([0.0; 3]) || scalars.iter().any(|k| !k.is_finite()) {
        return false;
    }

    // Menyaring sampel yang merupakan anggota himpunan.
    let anggota: Vec<Vec3> = samples
        .iter()
        .copied()
        .filter(|&v| in_set(v))
        .collect();

    // Memeriksa setiap vektor anggota himpunan.
    for &u in &anggota {
        // Memeriksa sifat tertutup terhadap penjumlahan.
        for &v in &anggota {
            let jumlah = [
                u[0] + v[0],
                u[1] + v[1],
                u[2] + v[2],
            ];

            if !in_set(jumlah) {
                return false;
            }
        }

        // Memeriksa sifat tertutup terhadap perkalian skalar.
        for &k in scalars {
            if !in_set(scale(u, k)) {
                return false;
            }
        }
    }

    // Seluruh syarat subruang terpenuhi pada sampel.
    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    // Menyiapkan tempat untuk menyimpan tiga vektor basis ortonormal.
    let mut basis = [[0.0; 3]; 3];

    // Memproses setiap vektor secara berurutan.
    for (i, mut sisa) in [v1, v2, v3].iter().copied().enumerate() {
        // Menolak vektor yang mengandung NaN atau infinity.
        if !sisa.iter().all(|x| x.is_finite()) {
            return None;
        }

        // Mengurangi proyeksi terhadap basis yang sudah terbentuk.
        for &e in &basis[..i] {
            let proyeksi = scale(e, dot(sisa, e));

            for j in 0..3 {
                sisa[j] -= proyeksi[j];
            }
        }

        // Menghitung panjang vektor hasil ortogonalisasi.
        let panjang = norm(sisa);

        // Menolak vektor tidak valid atau bergantung linear.
        if !panjang.is_finite() || panjang <= EPS {
            return None;
        }

        // Normalisasi agar panjang vektor menjadi satu.
        basis[i] = scale(sisa, 1.0 / panjang);
    }

    // Mengembalikan tiga vektor basis ortonormal.
    Some(basis)
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    // A v = v[0] * (kolom pertama) + v[1] * (kolom kedua).
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}
/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    // Perkalian dua matriks 2 x 2: baris x dikali kolom y.
    let kali = |x: Mat2, y: Mat2| -> Mat2 {
        let mut hasil = [[0.0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                hasil[i][j] = x[i][0] * y[0][j] + x[i][1] * y[1][j];
            }
        }
        hasil
    };
    // Urutan penting: A dikali M dulu, baru dikali B dari kanan.
    kali(kali(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let tr = trace_2x2(a);
    let mut disc = tr * tr - 4.0 * det_2x2(a);
    if disc.abs() <= EPS {
        disc = 0.0;
    }
    if disc < 0.0 {
        return None; // nilai eigen kompleks
    }
    let root = disc.sqrt();
    Some(((tr - root) / 2.0, (tr + root) / 2.0))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    // B = A - lambda I
    let b = [[a[0][0] - lambda, a[0][1]], [a[1][0], a[1][1] - lambda]];
    let det = det_2x2(b);
    if det.is_nan() || det.abs() > EPS {
        return None; // lambda bukan nilai eigen
    }
    // Ambil baris B yang bukan nol; vektor [-q, p] tegak lurus terhadap [p, q].
    for [p, q] in b {
        if p.abs() > EPS || q.abs() > EPS {
            return Some([-q, p]);
        }
    }
    // B = 0: semua vektor tak nol adalah vektor eigen.
    Some([1.0, 0.0])
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    let semua_berhingga = a.iter().flatten().chain(v.iter()).all(|x| x.is_finite());
    if !semua_berhingga || !lambda.is_finite() || !tol.is_finite() || tol < 0.0 {
        return false;
    }
    // Skala v dengan entri terbesarnya supaya A v tidak meluap.
    let skala = v[0].abs().max(v[1].abs());
    if skala == 0.0 {
        return false;
    }
    let w = [v[0] / skala, v[1] / skala];
    let norm_w = w[0].hypot(w[1]);
    // Syarat ||v|| > EPS (vektor nol bukan vektor eigen).
    if norm_w * skala <= EPS {
        return false;
    }
    let rx = a[0][0] * w[0] + a[0][1] * w[1] - lambda * w[0];
    let ry = a[1][0] * w[0] + a[1][1] * w[1] - lambda * w[1];
    rx.hypot(ry) <= tol * norm_w
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_anin;

#[cfg(test)]
mod tests_joce;

#[cfg(test)]
mod tests_kyla;
