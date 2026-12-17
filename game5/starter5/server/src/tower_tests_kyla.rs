use super::*;

fn buat_akun(conn: &Connection, nama: &str) -> i64 {
    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES (?1, 'fixture')",
        [nama],
    )
    .unwrap();
    let id = conn.last_insert_rowid();
    conn.execute("INSERT INTO player_saves (user_id) VALUES (?1)", [id])
        .unwrap();
    id
}

fn percobaan(id: &str, floor: u8) -> TowerAttempt {
    TowerAttempt {
        floor,
        attempt_id: id.into(),
        submitted_result: r#"["sample"]"#.into(),
        is_correct: true,
    }
}

#[test]
fn progres_dua_akun_tidak_tercampur() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    let kyla = buat_akun(&conn, "kyla");
    let budi = buat_akun(&conn, "budi");
    let db = Mutex::new(conn);

    // Kyla menyelesaikan lantai 1 dan 2.
    persist_attempt(&db, kyla, percobaan("k1", 1), |_, _| true).unwrap();
    let flags_kyla = persist_attempt(&db, kyla, percobaan("k2", 2), |_, _| true).unwrap();
    assert!(flags_kyla.subspace_verified && flags_kyla.ortho_gate_unlocked);
    assert!(flags_kyla.mirror_puzzle_solved && !flags_kyla.tower_boss_defeated);

    // Akun lain tetap kosong, dan lantai 2 belum terbuka untuknya.
    let conn = db.lock().unwrap();
    let flags_budi = TowerFlags::load(&conn, budi).unwrap();
    assert!(!flags_budi.subspace_verified && !flags_budi.ortho_gate_unlocked);
    assert!(!flags_budi.mirror_puzzle_solved && !flags_budi.tower_boss_defeated);
    drop(conn);
    let status = persist_attempt(&db, budi, percobaan("b2", 2), |_, _| true)
        .unwrap_err()
        .0;
    assert_eq!(status, StatusCode::CONFLICT);

    // Catatan audit hanya milik akun yang mengirim, dan progres Kyla tidak berubah.
    let conn = db.lock().unwrap();
    let hitung = |user: i64| -> i64 {
        conn.query_row(
            "SELECT count(*) FROM tower_audit_logs WHERE user_id = ?1",
            [user],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert_eq!((hitung(kyla), hitung(budi)), (2, 0));
    assert_eq!(TowerFlags::load(&conn, kyla).unwrap(), flags_kyla);
}