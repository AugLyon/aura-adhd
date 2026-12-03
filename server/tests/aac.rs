mod common;
use common::*;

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
async fn each_card_lists_what_usually_follows_in_order() {
    let app = setup().await;
    let token = register(&app).await;
    let (_, cards) = call(&app, "GET", "/api/v1/aac/cards", Some(&token), None).await;
    let card = |id: i64| cards.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap().clone();
    let label = |id: &Value| card(id.as_i64().unwrap())["label"].as_str().unwrap().to_string();
    let next = |id: i64| card(id)["next"].as_array().unwrap().iter().map(label).collect::<Vec<_>>();
    // "Con muốn" → the design's suggestions; a feeling offers "Giúp con"; a connecting word offers nothing.
    assert_eq!(next(1), ["Nước", "Nữa", "Cảm ơn"]);
    assert_eq!(next(8), ["Giúp con", "Cảm ơn"]);
    assert!(next(19).is_empty());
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
}
