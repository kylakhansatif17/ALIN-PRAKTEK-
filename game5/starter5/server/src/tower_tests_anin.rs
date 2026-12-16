use super::*;

fn gagal(_: u32, _: &str) -> bool {
    panic!("verifier belum tersedia")
}

#[test]
fn verifier_gagal_menghasilkan_503_tanpa_log() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES ('uji-anin', 'fixture')",
        [],
    )
    .unwrap();
    let user = conn.last_insert_rowid();
    conn.execute("INSERT INTO player_saves (user_id) VALUES (?1)", [user])
        .unwrap();
    let db = Mutex::new(conn);
    let req = TowerAttempt {
        floor: 1,
        attempt_id: "anin-1".into(),
        submitted_result: r#"["sample"]"#.into(),
        is_correct: true,
    };

    let status = persist_attempt(&db, user, req, gagal).unwrap_err().0;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let conn = db.lock().unwrap();
    let logs: i64 = conn
        .query_row("SELECT count(*) FROM tower_audit_logs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(logs, 0);
    let flags = TowerFlags::load(&conn, user).unwrap();
    assert!(!flags.subspace_verified && !flags.ortho_gate_unlocked);
}