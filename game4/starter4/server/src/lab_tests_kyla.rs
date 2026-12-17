use super::*;

fn verifier_gagal(_: u32, _: &str) -> bool {
    panic!("verifier belum tersedia")
}

#[test]
fn verifier_gagal_menghasilkan_503_tanpa_log() {
    // Database sementara di memori.
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES ('uji-kyla', 'fixture')",
        [],
    )
    .unwrap();
    let user = conn.last_insert_rowid();
    conn.execute("INSERT INTO player_saves (user_id) VALUES (?1)", [user])
        .unwrap();
    let db = Mutex::new(conn);
    let req = LabAttempt {
        room: 1,
        attempt_id: "kyla-1".into(),
        submitted_result: r#"["sample"]"#.into(),
        is_correct: true,
    };

    // Verifier yang panik harus menjadi status 503.
    let status = persist_attempt(&db, user, req, verifier_gagal)
        .unwrap_err()
        .0;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    // Tidak ada catatan audit dan tidak ada ruangan yang terbuka.
    let conn = db.lock().unwrap();
    let logs: i64 = conn
        .query_row("SELECT count(*) FROM spl_audit_logs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(logs, 0);
    let flags = LabFlags::load(&conn, user).unwrap();
    assert!(!flags.vault_unlocked && !flags.spl_calibrated);
    assert!(!flags.lift_activated && !flags.skill_rank_verified);
}