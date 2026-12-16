use super::*;

#[tokio::test]
async fn kiriman_tidak_valid_ditolak_tanpa_log() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    let app = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    let (set_cookie, _) = login_or_register(
        State(app.clone()),
        HeaderMap::new(),
        Json(Credentials {
            username: "uji-anin".into(),
            password: "fixture-password".into(),
        }),
    )
    .await
    .unwrap();
    let cookie = set_cookie[header::SET_COOKIE].to_str().unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::COOKIE,
        HeaderValue::from_str(cookie.split(';').next().unwrap()).unwrap(),
    );

    let ok = r#"["1"]"#.to_string();
    let too_many = serde_json::to_string(&vec!["1"; 33]).unwrap();
    let too_long = serde_json::to_string(&vec!["1".repeat(257)]).unwrap();
    let cases = [
        (0, "a".to_string(), ok.clone()),
        (5, "a".to_string(), ok.clone()),
        (1, "  ".to_string(), ok.clone()),
        (1, "a".repeat(129), ok.clone()),
        (1, "a".to_string(), "bukan json".to_string()),
        (1, "a".to_string(), "[]".to_string()),
        (1, "a".to_string(), too_many),
        (1, "a".to_string(), too_long),
    ];
    for (room, attempt_id, submitted_result) in cases {
        let req = LabAttempt {
            room,
            attempt_id,
            submitted_result,
            is_correct: true,
        };
        let status = lab_attempt(State(app.clone()), headers.clone(), Json(req))
            .await
            .unwrap_err()
            .0;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    let logs: i64 = app
        .db
        .lock()
        .unwrap()
        .query_row("SELECT count(*) FROM spl_audit_logs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(logs, 0);
}