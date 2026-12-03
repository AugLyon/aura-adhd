mod common;
use common::*;

fn labels(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn cards_cover_every_tab_with_six_each() {
    let app = setup().await;
    let token = register(&app).await;
    let (s, cards) = call(&app, "GET", "/api/v1/aac/cards", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    let count = |cat: &str| cards.as_array().unwrap().iter().filter(|c| c["category"] == cat).count();
    for cat in ["needs", "emotions", "food", "activities", "toys"] {
        assert_eq!(count(cat), 6, "{cat}");
    }
    assert_eq!(count("words"), 2);
    let first = &cards[0];
    assert_eq!((first["label"].as_str(), first["category"].as_str()), (Some("Con muốn"), Some("needs")));
}

#[tokio::test]
async fn prediction_after_con_muon_matches_the_design() {
    let app = setup().await;
    let token = register(&app).await;
    let (_, p) = call(&app, "GET", "/api/v1/aac/predict?last=1", Some(&token), None).await;
    assert_eq!(labels(&p), ["Nước", "Nữa", "Cảm ơn"]);

    // A feeling offers "Giúp con"; a connecting word offers nothing; unknown ids are fine.
    let (_, p) = call(&app, "GET", "/api/v1/aac/predict?last=8", Some(&token), None).await;
    assert_eq!(labels(&p), ["Giúp con", "Cảm ơn"]);
    let (_, p) = call(&app, "GET", "/api/v1/aac/predict?last=19", Some(&token), None).await;
    assert!(labels(&p).is_empty());
    let (s, p) = call(&app, "GET", "/api/v1/aac/predict?last=9999", Some(&token), None).await;
    assert_eq!((s, labels(&p).len()), (StatusCode::OK, 0));
}

#[tokio::test]
async fn every_suggestion_points_at_a_real_card() {
    let (app, db) = setup_with_db().await;
    let _ = app;
    let orphans: i64 = sqlx::query_scalar("SELECT count(*) FROM aac_next n LEFT JOIN aac_cards c ON c.id = n.next_card_id WHERE c.id IS NULL")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(orphans, 0);
}

#[tokio::test]
async fn aac_routes_need_login() {
    let app = setup().await;
    assert_eq!(call(&app, "GET", "/api/v1/aac/cards", None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, "GET", "/api/v1/aac/predict?last=1", None, None).await.0, StatusCode::UNAUTHORIZED);
}
