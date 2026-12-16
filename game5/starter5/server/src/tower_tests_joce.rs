use super::*;

#[test]
fn jawaban_salah_tidak_menghapus_progres_menara() {
    // Membuat database sementara untuk pengujian.
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();

    // Membuat akun pemain untuk pengujian.
    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES ('joce', 'fixture')",
        [],
    ).unwrap();

    let user_id = conn.last_insert_rowid();

    // Membuat data penyimpanan awal pemain.
    conn.execute(
        "INSERT INTO player_saves (user_id) VALUES (?1)",
        [user_id],
    ).unwrap();

    let db = Mutex::new(conn);

    // Menguji seluruh lantai menara dari lantai 1 sampai 3.
    for floor in 1..=3 {
        let percobaan = |id: &str| TowerAttempt {
            floor,
            attempt_id: format!("l{floor}-{id}"),
            submitted_result: format!(r#"["{id}"]"#),
            is_correct: true,
        };

        // Simulasi jawaban benar yang diterima server.
        let awal = persist_attempt(
            &db,
            user_id,
            percobaan("benar"),
            |_, _| true,
        ).unwrap();

        // Memastikan progres setiap lantai sudah sesuai.
        assert!(awal.subspace_verified && awal.ortho_gate_unlocked);
        assert_eq!(awal.mirror_puzzle_solved, floor >= 2);
        assert_eq!(awal.tower_boss_defeated, floor == 3);

        // Simulasi jawaban salah yang ditolak verifier server.
        let sesudah = persist_attempt(
            &db,
            user_id,
            percobaan("salah"),
            |_, _| false,
        ).unwrap();

        // Memastikan jawaban salah tidak mengubah progres.
        assert_eq!(sesudah, awal, "Progres lantai {floor} berubah");

        // Membaca kembali progres dari database.
        let conn = db.lock().unwrap();
        let tersimpan = TowerFlags::load(&conn, user_id).unwrap();

        // Memastikan progres di SQLite tetap tersimpan.
        assert_eq!(
            tersimpan,
            awal,
            "Progres SQLite lantai {floor} berubah"
        );
    }
}