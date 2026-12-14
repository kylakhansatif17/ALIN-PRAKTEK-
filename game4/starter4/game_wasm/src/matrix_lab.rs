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
        todo!("Tukarkan baris dengan kolom.")
    }
    pub fn det_obe(&self) -> Option<f64> {
        todo!("Gunakan OBE dan perhitungkan pertukaran baris.")
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        todo!("Gunakan eliminasi Gauss-Jordan. Periksa singularitas.")
    }
    
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        // Rank = banyak pivot, nulitas = banyak kolom - rank.
        let mut m = self.clone();
        let rank = rref(&mut m, self.cols).len();
        (rank, self.cols - rank)
    }
}

pub fn solve_spl_non_homogen(_a: &Matrix, _b: &[f64]) -> NonHomogenSolution {
    todo!("Bedakan solusi unik, tak hingga, dan sistem tidak konsisten.")
}
pub fn solve_spl_homogen(_a: &Matrix) -> HomogenSolution {
    todo!("Jika ada variabel bebas, kembalikan satu vektor kernel bukan nol.")
}
pub fn cross_product_3d(_a: [f64; 3], _b: [f64; 3]) -> [f64; 3] {
    todo!("Hitung hasil kali silang dengan kaidah tangan kanan.")
}

#[cfg(test)]
mod tests;
