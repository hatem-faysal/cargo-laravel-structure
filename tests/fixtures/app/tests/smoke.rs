use app::http::handlers::welcome;

#[test]
fn runs() {
    assert_eq!(app::run(), "welcome 3 posts");
    assert_eq!(welcome::show(), app::testing::create().replace(" posts", ""));
}
