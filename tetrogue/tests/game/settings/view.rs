use crate::fixtures::{count, frame, go, menu_items, texts, title_app};
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{MenuItem, Screen};

#[test]
fn 設定画面に見出しともどるが出る() {
    let mut app = title_app();
    go(&mut app, AppState::Settings);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<Screen>(&mut app), 1);
    assert!(texts(&mut app).contains(&"設定".to_string()));
    assert_eq!(count::<MenuItem>(&mut app), 1);
    assert_eq!(menu_items(&mut app), vec![("もどる".to_string(), true)]);
}
