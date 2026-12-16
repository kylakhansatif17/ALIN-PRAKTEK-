use super::*;

#[test]
fn jawaban_salah_tidak_menghapus_progres() {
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

    // Menguji seluruh ruangan dari B1 sampai B4.
    for room in 1..=4 {
        let percobaan = |id: &str| LabAttempt {
            room,
            attempt_id: format!("b{room}-{id}"),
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

        // Simulasi jawaban salah yang ditolak verifier server.
        let sesudah = persist_attempt(
            &db,
            user_id,
            percobaan("salah"),
            |_, _| false,
        ).unwrap();

        // Memastikan jawaban salah tidak mengubah progres.
        assert_eq!(sesudah, awal, "Progres B{room} berubah");

        // Membaca kembali progres dari database.
        let conn = db.lock().unwrap();
        let tersimpan = LabFlags::load(&conn, user_id).unwrap();

        // Memastikan progres yang tersimpan tetap sama.
        assert_eq!(tersimpan, awal);

        // Memeriksa status setiap ruangan.
        assert!(tersimpan.vault_unlocked);
        assert_eq!(tersimpan.spl_calibrated, room >= 2);
        assert_eq!(tersimpan.lift_activated, room >= 3);
        assert_eq!(tersimpan.skill_rank_verified, room >= 4);
    }
}