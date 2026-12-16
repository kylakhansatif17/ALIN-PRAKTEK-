pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

/// Eliminasi Gauss-Jordan: ubah `m` menjadi bentuk eselon baris tereduksi.
/// Pivot hanya dicari pada `pivot_cols` kolom pertama.
/// Mengembalikan indeks kolom pivot, berurutan dari baris teratas.
fn rref(m: &mut Matrix, pivot_cols: usize) -> Vec<usize> {
    let mut pivots = Vec::new();
    let mut row = 0;
    for col in 0..pivot_cols {
        if row == m.rows {
            break;
        }
        // Pilih baris dengan nilai mutlak terbesar sebagai pivot.
        let mut best = row;
        for r in row + 1..m.rows {
            if m.get(r, col).abs() > m.get(best, col).abs() {
                best = r;
            }
        }
        if m.get(best, col).abs() <= EPS {
            continue;
        }
        // OBE 1: tukar baris pivot ke atas.
        for c in 0..m.cols {
            let (a, b) = (m.get(row, c), m.get(best, c));
            m.set(row, c, b);
            m.set(best, c, a);
        }
        // OBE 2: jadikan pivot bernilai 1.
        let pivot = m.get(row, col);
        for c in 0..m.cols {
            m.set(row, c, m.get(row, c) / pivot);
        }
        // OBE 3: nolkan entri lain pada kolom pivot.
        for r in 0..m.rows {
            if r == row {
                continue;
            }
            let factor = m.get(r, col);
            for c in 0..m.cols {
                m.set(r, c, m.get(r, c) - factor * m.get(row, c));
            }
        }
        pivots.push(col);
        row += 1;
    }
    pivots
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
        pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        // Jumlah kolom A harus sama dengan jumlah baris B.
        if self.cols != rhs.rows {
            return None;
        }
        let mut out = Matrix::new(self.rows, rhs.cols, vec![0.0; self.rows * rhs.cols]);
        for i in 0..self.rows {
            for j in 0..rhs.cols {
                // Entri (i, j) = baris i dari A dikali kolom j dari B.
                let sum = (0..self.cols).map(|k| self.get(i, k) * rhs.get(k, j)).sum();
                out.set(i, j, sum);
            }
        }
        Some(out)
    }

    pub fn transpose(&self) -> Matrix {
        let mut data = Vec::with_capacity(self.data.len());
        for col in 0..self.cols {
            for row in 0..self.rows {
                data.push(self.get(row, col));
            }
        }
        Matrix::new(self.cols, self.rows, data)
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut det = 1.0;
        for col in 0..n {
            // Pilih pivot dengan nilai mutlak terbesar di kolom ini.
            let pivot = (col..n)
                .max_by(|&i, &j| a.get(i, col).abs().total_cmp(&a.get(j, col).abs()))?;
            if a.get(pivot, col).abs() <= EPS {
                return Some(0.0);
            }
            if pivot != col {
                for k in 0..n {
                    a.data.swap(pivot * n + k, col * n + k);
                }
                det = -det; // tukar baris membalik tanda determinan
            }
            let p = a.get(col, col);
            det *= p;
            for row in col + 1..n {
                let factor = a.get(row, col) / p;
                for k in col..n {
                    let value = a.get(row, k) - factor * a.get(col, k);
                    a.set(row, k, value);
                }
            }
        }
        Some(det)
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        // Mulai dari matriks identitas; setiap OBE pada A diterapkan juga ke sini.
        let mut inv = Matrix::new(n, n, vec![0.0; n * n]);
        for i in 0..n {
            inv.set(i, i, 1.0);
        }
        for col in 0..n {
            let pivot = (col..n)
                .max_by(|&i, &j| a.get(i, col).abs().total_cmp(&a.get(j, col).abs()))?;
            if a.get(pivot, col).abs() <= EPS {
                return None; // singular
            }
            for k in 0..n {
                a.data.swap(pivot * n + k, col * n + k);
                inv.data.swap(pivot * n + k, col * n + k);
            }
            let p = a.get(col, col);
            for k in 0..n {
                a.set(col, k, a.get(col, k) / p);
                inv.set(col, k, inv.get(col, k) / p);
            }
            for row in 0..n {
                if row == col {
                    continue;
                }
                let factor = a.get(row, col);
                for k in 0..n {
                    a.set(row, k, a.get(row, k) - factor * a.get(col, k));
                    inv.set(row, k, inv.get(row, k) - factor * inv.get(col, k));
                }
            }
        }
        Some(inv)
    }
    
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        // Rank = banyak pivot, nulitas = banyak kolom - rank.
        let mut m = self.clone();
        let rank = rref(&mut m, self.cols).len();
        (rank, self.cols - rank)
    }
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    // Pastikan jumlah baris matriks sesuai dengan panjang vektor b.
    assert_eq!(a.rows, b.len());

    // Membentuk matriks augmented [A | b].
    let mut data = Vec::with_capacity(a.rows * (a.cols + 1));

    for (i, &nilai_b) in b.iter().enumerate() {
        for j in 0..a.cols {
            data.push(a.get(i, j));
        }
        data.push(nilai_b);
    }

    let mut augmented = Matrix::new(a.rows, a.cols + 1, data);

    // Melakukan eliminasi Gauss-Jordan menggunakan fungsi rref.
    let pivots = rref(&mut augmented, a.cols);

    // Memeriksa apakah terdapat baris [0 ... 0 | c] dengan c != 0.
    for i in 0..a.rows {
        let semua_nol = (0..a.cols)
            .all(|j| augmented.get(i, j).abs() <= EPS);

        if semua_nol && augmented.get(i, a.cols).abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }

    // Jika terdapat variabel bebas, solusi tak hingga.
    if pivots.len() < a.cols {
        return NonHomogenSolution::Infinite;
    }

    // Jika setiap variabel memiliki pivot, solusi unik.
    let mut solusi = vec![0.0; a.cols];

    for (i, &kolom) in pivots.iter().enumerate() {
        solusi[kolom] = augmented.get(i, a.cols);
    }

    NonHomogenSolution::Unique(solusi)
}
pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    // Menyalin matriks agar matriks asli tidak berubah.
    let mut matriks = a.clone();

    // Melakukan eliminasi Gauss-Jordan.
    let pivots = rref(&mut matriks, a.cols);

    // Jika semua kolom memiliki pivot, hanya ada solusi trivial.
    if pivots.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }

    // Mencari kolom pertama yang merupakan variabel bebas.
    let kolom_bebas = (0..a.cols)
        .find(|col| !pivots.contains(col))
        .expect("Harus ada variabel bebas");

    // Membentuk vektor solusi awal dengan semua elemen nol.
    let mut solusi = vec![0.0; a.cols];

    // Menetapkan satu variabel bebas bernilai 1.
    solusi[kolom_bebas] = 1.0;

    // Menghitung nilai variabel pivot berdasarkan hasil RREF.
    for (i, &kolom_pivot) in pivots.iter().enumerate() {
        solusi[kolom_pivot] = -matriks.get(i, kolom_bebas);
    }

    // Mengembalikan satu solusi nontrivial.
    HomogenSolution::NonTrivial(solusi)
}
pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    // Menghitung komponen x dari hasil kali silang.
    let x = a[1] * b[2] - a[2] * b[1];

    // Menghitung komponen y dari hasil kali silang.
    let y = a[2] * b[0] - a[0] * b[2];

    // Menghitung komponen z dari hasil kali silang.
    let z = a[0] * b[1] - a[1] * b[0];

    // Mengembalikan vektor yang tegak lurus terhadap a dan b.
    [x, y, z]
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_anin;

#[cfg(test)]
mod tests_joce;

#[cfg(test)]
mod tests_kyla;
