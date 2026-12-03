use tetrogue::game::title::component::{Choice, Menu};

#[test]
fn メニューは先頭の項目から始まる() {
    assert_eq!(Menu::default().selected(), Choice::Start);
}

#[test]
fn 上下で項目を選び_端では反対側へ回る() {
    let menu = Menu::default();
    assert_eq!(menu.down().selected(), Choice::Quit);
    assert_eq!(menu.down().down().selected(), Choice::Start);
    assert_eq!(menu.up().selected(), Choice::Quit);
    assert_eq!(menu.up().up().selected(), Choice::Start);
}
