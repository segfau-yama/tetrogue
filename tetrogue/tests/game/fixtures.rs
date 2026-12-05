use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use num_complex::Complex;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use tetrogue::game;
use tetrogue::game::battle::component::AttackQueue;
use tetrogue::game::battle::component::Bout;
use tetrogue::game::board::component::MISS_PAUSE;
use tetrogue::game::board::component::{Defeated, Field};
use tetrogue::game::core::adapter::{Active, ActiveMino, ActiveMinoReadOnly};
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::debuff::system::ApplyDebuff;
use tetrogue::game::enemy::component::{AttackBar, Enemy, Health};
use tetrogue::game::hold::component::{HoldLocked, Stored};
use tetrogue::game::mino::component::LockDownRule;
use tetrogue::game::next::component::{NextCount, Queued};
use tetrogue::game::relic::component::Gained;
use tetrogue::game::run::component::{Life, Run};
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::component::{
    ActiveDebuff, BoardSize, Caption, Card, Debuff, Group, InstanceOf, Instances, Limit, Player,
    Relic,
};
use tetrogue::game::shared::layout::SELECTED_COLOR;
use tetrogue::game::shared::message::Locked;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::system::Grant;
use tetrogue::game::shared::ui::component::Menu;

/// 古典ルールの操作中のミノ(ロックダウンの回数・猶予とも 0)。
pub fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    mino_with_lock(kind, i, j, direction, 0, 0, 0)
}

/// ロックダウンの回数・猶予時間(ミリ秒)を指定した、操作中のミノ。
pub fn mino_with_lock(
    kind: MinoKind,
    i: i32,
    j: i32,
    direction: Direction,
    count: u32,
    timer_ms: u64,
    lock_ms: u64,
) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        LockDownState::new(
            count,
            Duration::from_millis(timer_ms),
            Duration::from_millis(lock_ms),
            None,
            i,
            count,
        ),
    )
}

/// 直前の操作が回転だった、操作中のミノ。
pub fn rotated_mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        LockDownState::new(
            0,
            Duration::ZERO,
            Duration::ZERO,
            Some(Direction::North),
            i,
            0,
        ),
    )
}

/// 文字列の行から盤面を作る。`#` が固定済みのブロック、`.` が空き。
pub fn board(rows: &[&str], hidden_rows: usize) -> Board {
    Board::from_rows(
        rows.iter()
            .map(|line| {
                line.chars()
                    .map(|c| Complex::new(if c == '#' { 1 } else { 0 }, 0))
                    .collect()
            })
            .collect(),
        hidden_rows,
    )
}

/// ミノの座標を、`(i, j)` の昇順に並べて返す。
pub fn cells(mino: &Mino) -> Vec<(i32, i32)> {
    mino.cells()
        .into_iter()
        .map(|c| (c.i, c.j))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// 盤面の最下段の行(幅 10、見える 20 行、隠し 20 行)。
pub const BOTTOM: i32 = 39;

/// 空の盤面(幅 10、見える 20 行、隠し 20 行)。
pub fn empty_board() -> Board {
    Board::new(10, 20, 20)
}

/// 盤面を、`edit` でセルを書き換えて作り直す。
pub fn edited(board: &Board, edit: impl Fn(i32, i32, Complex<i32>) -> Complex<i32>) -> Board {
    let rows = board
        .rows()
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .enumerate()
                .map(|(j, &cell)| edit(i as i32, j as i32, cell))
                .collect()
        })
        .collect();
    Board::from_rows(rows, board.hidden_rows())
}

/// `open` のセルだけを空けた盤面(ほかはすべてふさぐ)。
pub fn open_only(open: &[Index]) -> Board {
    edited(&empty_board(), |i, j, _| {
        if open.contains(&Index { i, j }) {
            Complex::ZERO
        } else {
            block()
        }
    })
}

/// 固定済みのブロックのセル。
pub fn block() -> Complex<i32> {
    Complex::new(MinoKind::Z.id(), 0)
}

/// タイトルから始まるアプリ。`game::Plugin` と、手で進める時間とキー入力だけで動く(ウィンドウは開かない)。
/// 最初の更新まで進めてあるので、タイトルの Entity がある。
pub fn title_app() -> App {
    title_app_with(None)
}

/// `title_app` と同じで、保存先を指定できる(指定がなければ、保存しない `SaveStore::Memory`)。
pub fn title_app_with(store: Option<SaveStore>) -> App {
    let mut app = App::new();
    if let Some(store) = store {
        app.insert_resource(store);
    }
    // 画面が読む `Textures` とフォントが build で `AssetServer`・`Assets` を使うので、アセットの仕組みだけ入れる(読み込みは起きない)。
    app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Font>()
        .add_plugins(game::Plugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )));
    app.update();
    app
}

/// `state` へ進める(遷移は、次の更新の最初に行われる)。前のキーの状態を消してから、1回更新して、遷移を済ませる。
pub fn go(app: &mut App, state: AppState) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(state);
    app.update();
}

/// いまの State。
pub fn state_of(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

/// 1階の戦闘中のアプリ。プレイヤーの Entity、操作中のミノ、Next、敵がある。
pub fn app() -> App {
    battle_app(1)
}

/// `floor` 階の戦闘中のアプリ(それまでの階は、スコア 0 で勝ったことにする)。
pub fn battle_app(floor: u32) -> App {
    let mut app = title_app();
    go(&mut app, AppState::Battle);
    if floor > 1 {
        set_run(
            &mut app,
            (1..floor).fold(Run::default(), |run, _| run.won(0, 0)),
        );
        go(&mut app, AppState::Battle);
    }
    app
}

/// レリックを持った1階の戦闘中のアプリ。`relics` は(保存名、数)の一覧で、定義に `Grant` を積んでから戦闘を作り直す(`go(Battle)`)。
/// ルールの値は、戦闘の開始時に、持っているレリックから各フォルダの system が作り直す。描画の Entity と待ち行列は、戦闘の開始時と最初の更新で作られる。
pub fn battle_app_with_relics(relics: &[(&str, u32)]) -> App {
    battle_app_with(relics, |_| {})
}

/// `battle_app_with_relics` と同じで、レリックが持ち主でないルールの Component(`GravityInterval`、`OffsetRate`、`BoardSize`、`ScoreTable` など)を、
/// `rules` でプレイヤーの Entity に入れてから、戦闘を作り直す。レリックの Component(`LockDownRule` など)は、作り直しで上書きされるので、`relics` で表す。
pub fn battle_app_with(relics: &[(&str, u32)], rules: impl FnOnce(&mut EntityWorldMut)) -> App {
    let mut app = app();
    grant_all(&mut app, relics);
    let player = player(&mut app);
    rules(&mut app.world_mut().entity_mut(player));
    go(&mut app, AppState::Battle);
    app
}

/// 保存名 `name` のレリックの定義の Entity。
pub fn definition(app: &mut App, name: &str) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<(Entity, &Name), (With<Relic>, With<Limit>)>()
        .iter(world)
        .find(|(_, definition)| definition.as_str() == name)
        .map(|(entity, _)| entity)
        .unwrap_or_else(|| panic!("定義がある: {name}"))
}

/// `relics`(保存名、数)を、プレイヤーに持たせる(`Grant` を、数だけ積む)。上限は `Grant` が守る。戦闘は作り直さない。
pub fn grant_all(app: &mut App, relics: &[(&str, u32)]) {
    let player = player(app);
    for &(name, count) in relics {
        let definition = definition(app, name);
        for _ in 0..count {
            app.world_mut()
                .commands()
                .entity(definition)
                .queue(Grant::new(player));
        }
    }
    app.world_mut().flush();
}

/// 持っているレリックをすべて手放す(持っている1つの Entity を消す)。
pub fn drop_relics(app: &mut App) {
    let world = app.world_mut();
    let owned = world
        .query_filtered::<Entity, (With<Relic>, With<InstanceOf>)>()
        .iter(world)
        .collect::<Vec<_>>();
    owned.into_iter().for_each(|entity| {
        world.despawn(entity);
    });
}

/// 勝って、獲得画面に入るまで進める(敵を倒し、判定の更新と、遷移の更新)。`score` は、その戦闘のスコア。
pub fn win(app: &mut App, score: u64) {
    kill_enemy(app, score);
    frame(app, 16, &[], &[]);
    frame(app, 16, &[], &[]);
}

/// 勝って、獲得画面でカードは先頭を選んで、次の階の戦闘に入るまで進める。
pub fn win_and_pick(app: &mut App, score: u64) {
    win(app, score);
    tap(app, KeyCode::Enter);
    frame(app, 16, &[], &[]);
}

/// 勝って、獲得画面でスキップ(最後の項目)を決めて、次の階の戦闘に入るまで進める。
pub fn win_and_skip(app: &mut App, score: u64) {
    win(app, score);
    select_last(app);
    tap(app, KeyCode::Enter);
    frame(app, 16, &[], &[]);
}

/// 永続のレリックを持つ保存データ(5d のショップの API は足さず、toml から作る)。名前は保存名で、知らない名前でもよい。
pub fn profile_with_relics(relics: &[(&str, u32)]) -> Profile {
    let owned = relics.iter().copied().collect::<BTreeMap<_, _>>();
    let text = format!("[relics]\n{}", toml::to_string(&owned).expect("書ける"));
    toml::from_str(&text).expect("読める")
}

/// すべてのレリックの(保存名、上限)。
pub const LIMITS: [(&str, u32); 7] = [
    ("srs", 1),
    ("lock_down", 5),
    ("hold", 1),
    ("next", 6),
    ("seven_bag", 1),
    ("ghost", 1),
    ("color", 1),
];

/// すべてのレリックを上限まで持った持ち物(保存名と数の一覧)から、`name` だけを `count` にしたもの。
/// 獲得画面の候補が `name` だけ(`count` が上限未満のとき)になる。
pub fn all_but(name: &str, count: u32) -> Vec<(&'static str, u32)> {
    LIMITS
        .into_iter()
        .map(|(other, limit)| (other, if other == name { count } else { limit }))
        .collect()
}

/// 獲得画面で自動で取ったレリックの保存名。
pub fn gained_of(app: &mut App) -> String {
    let world = app.world_mut();
    let gained = world.query::<&Gained>().single(world).unwrap().definition();
    world.get::<Name>(gained).unwrap().as_str().to_string()
}

/// 持っているレリックの、保存名ごとの数。
pub fn relics_of(app: &mut App) -> BTreeMap<String, u32> {
    let world = app.world_mut();
    world
        .query_filtered::<(&Name, &Instances), With<Relic>>()
        .iter(world)
        .map(|(name, instances)| (name.as_str().to_string(), instances.len() as u32))
        .collect()
}

/// `ms` ミリ秒進めて1回更新する。前の更新のキーを消してから、`pressed` を押し、`released` を離す。
pub fn frame(app: &mut App, ms: u64, pressed: &[KeyCode], released: &[KeyCode]) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        ms,
    )));
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    pressed.iter().for_each(|&key| input.press(key));
    released.iter().for_each(|&key| input.release(key));
    app.update();
}

/// `frame` と同じだが、そのあと、予約された State の遷移を取り消す。敗北のあとの盤面や操作を、ラン終了に進まないまま確かめるために使う。
/// 勝敗は `BattleJudged` で1戦闘に1回だけ決まるので、取り消したあとに更新を続けても、`BattleWon`・`RunEnded` は二重に出ない。
pub fn frame_held(app: &mut App, ms: u64, pressed: &[KeyCode], released: &[KeyCode]) {
    frame(app, ms, pressed, released);
    *app.world_mut().resource_mut::<NextState<AppState>>() = NextState::Unchanged;
}

/// 時間だけを進める(キーは押さない)。1回の更新の時間は 250 ミリ秒までに切り詰められるので、100 ミリ秒ずつ進める。
pub fn wait(app: &mut App, ms: u64) {
    (0..ms / 100).for_each(|_| frame(app, 100, &[], &[]));
    if !ms.is_multiple_of(100) {
        frame(app, ms % 100, &[], &[]);
    }
}

/// 操作中のミノ。
pub fn moving(app: &mut App) -> Mino {
    let world = app.world_mut();
    world
        .query::<ActiveMinoReadOnly>()
        .single(world)
        .expect("操作中のミノがある")
        .mino()
}

/// 保管中のミノの種類と使用済みかどうか(なければ `None`)。
pub fn held(app: &mut App) -> Option<(MinoKind, bool)> {
    let world = app.world_mut();
    world
        .query_filtered::<(&MinoKind, Has<HoldLocked>), With<Stored>>()
        .iter(world)
        .next()
        .map(|(&kind, locked)| (kind, locked))
}

/// 操作中のミノの Entity。
pub fn moving_entity(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<Active>>()
        .single(world)
        .expect("操作中のミノがある")
}

/// 操作中のミノを `mino` に置き換える。
pub fn put(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    let mut query = world.query::<ActiveMino>();
    query
        .single_mut(world)
        .expect("操作中のミノがある")
        .set(mino);
}

/// 操作中のミノの Entity を消す(固定したあとのように、次のミノが出る)。
pub fn remove_moving(app: &mut App) {
    let entity = moving_entity(app);
    app.world_mut().despawn(entity);
}

/// すべてのミノの Entity が役割の不変条件(排他と、役割に応じた部品の有無)を満たすことを確かめる。
pub fn assert_mino_invariants(app: &mut App) {
    let world = app.world_mut();
    let mut active_count = 0;
    let mut stored_count = 0;
    for (entity, queued, active, stored, index, direction, lock_down, hold_locked) in world
        .query_filtered::<(
            Entity,
            Has<Queued>,
            Has<Active>,
            Has<Stored>,
            Has<Index>,
            Has<Direction>,
            Has<LockDownState>,
            Has<HoldLocked>,
        ), With<MinoKind>>()
        .iter(world)
    {
        let roles = usize::from(queued) + usize::from(active) + usize::from(stored);
        assert_eq!(
            roles, 1,
            "{entity:?}: 役割は排他に1つだけ (queued={queued}, active={active}, stored={stored})"
        );
        if active {
            active_count += 1;
            assert!(
                index && direction && lock_down,
                "{entity:?}: Active は Index・Direction・LockDownState をすべて持つ"
            );
            assert!(!hold_locked, "{entity:?}: Active は HoldLocked を持たない");
        } else {
            assert!(
                !index && !direction && !lock_down,
                "{entity:?}: Active 以外は Index・Direction・LockDownState を持たない"
            );
            if queued {
                assert!(!hold_locked, "{entity:?}: Queued は HoldLocked を持たない");
            }
            if stored {
                stored_count += 1;
            }
        }
    }
    assert!(active_count <= 1, "Active は高々1つ: {active_count}");
    assert!(stored_count <= 1, "Stored は高々1つ: {stored_count}");
}

pub fn set_board(app: &mut App, board: Board) {
    let world = app.world_mut();
    *world.query::<&mut Board>().single_mut(world).unwrap() = board;
}

/// プレイヤーの盤面の大きさ。
pub fn size_of(app: &mut App) -> BoardSize {
    let world = app.world_mut();
    *world
        .query_filtered::<&BoardSize, With<Player>>()
        .single(world)
        .unwrap()
}

pub fn board_of(app: &mut App) -> Board {
    let world = app.world_mut();
    world.query::<&Board>().single(world).unwrap().clone()
}

pub fn score_of(app: &mut App) -> ScoreBoard {
    let world = app.world_mut();
    *world.query::<&ScoreBoard>().single(world).unwrap()
}

pub fn set_lock_down(app: &mut App, lock_down: LockDownRule) {
    let world = app.world_mut();
    *world
        .query_filtered::<&mut LockDownRule, With<Player>>()
        .single_mut(world)
        .unwrap() = lock_down;
}

pub fn is_defeated(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query::<&Defeated>().iter(world).count() == 1
}

/// これまでに出た `Locked` を取り出す。
pub fn locked(app: &mut App) -> Vec<Locked> {
    app.world_mut()
        .resource_mut::<Messages<Locked>>()
        .drain()
        .collect()
}

/// 待ち行列(`Queued`)のミノの数。
pub fn next_count(app: &mut App) -> usize {
    count::<Queued>(app)
}

/// 画面に出す Next の数を変える。
pub fn set_next_count(app: &mut App, count: usize) {
    let world = app.world_mut();
    *world
        .query_filtered::<&mut NextCount, With<Player>>()
        .single_mut(world)
        .unwrap() = NextCount::new(count);
}

/// 接地した位置(最下段)の、ロックダウンなし(古典ルール)の T。
pub fn grounded_t() -> Mino {
    mino(MinoKind::T, BOTTOM - 1, 3, Direction::North)
}

/// 空中の、ロックダウンなし(古典ルール)の T。
pub fn floating_t() -> Mino {
    mino(MinoKind::T, 2, 3, Direction::North)
}

/// 得点板を、得点 `score` だけが入った値に置き換える。
pub fn set_score(app: &mut App, score: u64) {
    let world = app.world_mut();
    *world.query::<&mut ScoreBoard>().single_mut(world).unwrap() =
        ScoreBoard::new(score, 0, 0, false, 0, None, false);
}

/// プレイヤーの Entity。
pub fn player(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .unwrap()
}

/// 盤面の Entity(`Field`)。
pub fn field(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<Field>>()
        .single(world)
        .unwrap()
}

pub fn queue_of(app: &mut App) -> AttackQueue {
    let world = app.world_mut();
    world.query::<&AttackQueue>().single(world).unwrap().clone()
}

pub fn set_queue(app: &mut App, queue: AttackQueue) {
    let world = app.world_mut();
    *world.query::<&mut AttackQueue>().single_mut(world).unwrap() = queue;
}

pub fn health_of(app: &mut App) -> Health {
    let world = app.world_mut();
    *world.query::<&Health>().single(world).unwrap()
}

pub fn set_health(app: &mut App, health: Health) {
    let world = app.world_mut();
    *world.query::<&mut Health>().single_mut(world).unwrap() = health;
}

pub fn set_bar(app: &mut App, bar: AttackBar) {
    let world = app.world_mut();
    *world.query::<&mut AttackBar>().single_mut(world).unwrap() = bar;
}

pub fn bar_of(app: &mut App) -> AttackBar {
    let world = app.world_mut();
    *world.query::<&AttackBar>().single(world).unwrap()
}

pub fn enemy_of(app: &mut App) -> Enemy {
    let world = app.world_mut();
    *world.query::<&Enemy>().single(world).unwrap()
}

pub fn run_of(app: &mut App) -> Run {
    let world = app.world_mut();
    *world
        .query_filtered::<&Run, With<Player>>()
        .single(world)
        .unwrap()
}

/// プレイヤーの `Run` を `run` に入れ替える(戦闘はそのまま。階の敵などを作り直すなら、そのあと `go(Battle)`)。
pub fn set_run(app: &mut App, run: Run) {
    let world = app.world_mut();
    *world
        .query_filtered::<&mut Run, With<Player>>()
        .single_mut(world)
        .unwrap() = run;
}

/// プレイヤーの残りのライフを `life` にする。
pub fn set_life(app: &mut App, life: u32) {
    let world = app.world_mut();
    *world
        .query_filtered::<&mut Life, With<Player>>()
        .single_mut(world)
        .unwrap() = Life::new(life);
}

/// プレイヤーの残りのライフ。
pub fn life_of(app: &mut App) -> Life {
    let world = app.world_mut();
    *world
        .query_filtered::<&Life, With<Player>>()
        .single(world)
        .unwrap()
}

/// 最後のライフでミスして(出現位置をふさぐブロックアウト)、止まる時間が過ぎて、`RunEnd` に変わるまで進める。
pub fn lose_run(app: &mut App) {
    set_life(app, 1);
    block_spawn(app);
    wait(app, MISS_PAUSE.as_millis() as u64 + 100);
    frame(app, 16, &[], &[]);
}

/// 戦闘の記録(経過時間、最大の REN)。
pub fn bout_of(app: &mut App) -> Bout {
    let world = app.world_mut();
    *world.query::<&Bout>().single(world).unwrap()
}

/// 項目(`MenuItem`)の中の最初の文字。
pub fn item_text(app: &mut App, item: Entity) -> String {
    let world = app.world_mut();
    let children = world
        .get::<Children>(item)
        .expect("項目は子を持つ")
        .to_vec();
    children
        .into_iter()
        .find_map(|child| world.get::<Text>(child).map(|text| text.0.clone()))
        .expect("項目に文字がある")
}

/// 項目(`MenuItem`)配下(子・孫)のすべての文字を深さ優先で集める。
pub fn item_texts(app: &mut App, item: Entity) -> Vec<String> {
    fn collect(world: &World, entity: Entity, out: &mut Vec<String>) {
        if let Some(text) = world.get::<Text>(entity) {
            out.push(text.0.clone());
        }
        if let Some(children) = world.get::<Children>(entity) {
            for child in children.iter() {
                collect(world, child, out);
            }
        }
    }
    let mut out = Vec::new();
    collect(app.world(), item, &mut out);
    out
}

/// 項目が選ばれている(枠が選択色)なら真。
pub fn is_selected(app: &mut App, item: Entity) -> bool {
    app.world()
        .get::<BorderColor>(item)
        .expect("項目は枠を持つ")
        .top
        == SELECTED_COLOR
}

/// 唯一のメニューの項目の(文字、選ばれているか)。並びは、子の順。
pub fn menu_items(app: &mut App) -> Vec<(String, bool)> {
    let world = app.world_mut();
    let children = world
        .query_filtered::<&Children, With<Menu>>()
        .single(world)
        .expect("メニューは1つ")
        .to_vec();
    children
        .into_iter()
        .map(|item| (item_text(app, item), is_selected(app, item)))
        .collect()
}

/// 画面のすべての文字(UI の `Text` と、戦闘画面の `Text2d`)。
pub fn texts(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut shown = world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    shown.extend(
        world
            .query::<&Text2d>()
            .iter(world)
            .map(|text| text.0.clone()),
    );
    shown
}

/// `T` を持つ Entity の数。
pub fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<T>>().iter(world).count()
}

/// 敗北の覆いが出るように、出現位置をふさいで、次のミノを出す(ブロックアウト)。更新はしない。
pub fn block_spawn(app: &mut App) {
    set_board(
        app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    remove_moving(app);
}

/// 敵を倒す。HP を 1 にして、得点を入れる(次の更新で、ダメージが入って倒れる)。
pub fn kill_enemy(app: &mut App, score: u64) {
    set_health(app, Health::new(1));
    set_score(app, score);
}

/// キーを1回押して離す(押した更新で、`just_pressed` になる)。
pub fn tap(app: &mut App, key: KeyCode) {
    frame(app, 16, &[key], &[key]);
}

/// メニューの最後の項目を選ぶ(下キーを、項目の数より多く押す。下は、最後の項目で止まる)。
pub fn select_last(app: &mut App) {
    for _ in 0..12 {
        tap(app, KeyCode::ArrowDown);
    }
}

/// ラン終了画面から、決定キーでショップへ進み、「もどる」(最後の項目)を決めて、タイトルへ戻る。
pub fn run_end_to_title(app: &mut App) {
    tap(app, KeyCode::Enter);
    frame(app, 16, &[], &[]);
    leave_shop(app);
}

/// ショップで「もどる」(最後の項目)を決めて、タイトルへ戻る。
pub fn leave_shop(app: &mut App) {
    select_last(app);
    tap(app, KeyCode::Enter);
    frame(app, 16, &[], &[]);
}

/// 一時フォルダ(`std::env::temp_dir()` 配下の一意な名前)。テストが panic しても、落とすときに中身ごと消す。
pub struct TempDir(std::path::PathBuf);

impl TempDir {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "tetrogue-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    pub fn path(&self) -> &std::path::Path {
        &self.0
    }

    /// フォルダの中のセーブのファイルの場所。
    pub fn save(&self) -> std::path::PathBuf {
        self.0.join("save.toml")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// カードの定義を、`cards`(名前、上限、持っている数)だけにする。もとの定義(持っているものも含む)はすべて消す。
/// 持っている数は、`Player` に `Grant` を積んで作る。説明は、すべて「説明」。
pub fn set_cards(app: &mut App, cards: &[(&'static str, u32, u32)]) {
    let world = app.world_mut();
    let old = world
        .query_filtered::<Entity, With<Card>>()
        .iter(world)
        .collect::<Vec<_>>();
    old.into_iter().for_each(|entity| {
        world.despawn(entity);
    });
    let player = player(app);
    for &(name, limit, owned) in cards {
        let definition = app
            .world_mut()
            .spawn((
                Card,
                Limit::new(limit),
                Caption::new(name, name, "説明"),
                Name::new(name),
            ))
            .id();
        for _ in 0..owned {
            app.world_mut()
                .commands()
                .entity(definition)
                .queue(Grant::new(player));
        }
    }
    app.world_mut().flush();
}

/// カードの定義 `names` を、同じ組(`Group`)`group` に入れる。
pub fn set_group(app: &mut App, names: &[&str], group: &'static str) {
    let world = app.world_mut();
    let members = world
        .query_filtered::<(Entity, &Name), With<Card>>()
        .iter(world)
        .filter(|(_, name)| names.contains(&name.as_str()))
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    assert_eq!(members.len(), names.len());
    members.into_iter().for_each(|entity| {
        world.entity_mut(entity).insert(Group::new(group));
    });
}

/// 持っているカードの、名前ごとの数。
pub fn cards_of(app: &mut App) -> BTreeMap<String, u32> {
    let world = app.world_mut();
    world
        .query_filtered::<(&Name, &Instances), With<Card>>()
        .iter(world)
        .map(|(name, instances)| (name.as_str().to_string(), instances.len() as u32))
        .collect()
}

/// 勝って、獲得画面に入るまで進める(その前に、カードの定義を `cards` にする)。
pub fn to_reward(cards: &[(&'static str, u32, u32)]) -> App {
    let mut app = battle_app(1);
    set_cards(&mut app, cards);
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    app
}

/// `cards`(名前、数)を、プレイヤーに持たせる(`Grant` を、数だけ積む)。上限は `Grant` が守る。戦闘は作り直さない。
pub fn grant_cards(app: &mut App, cards: &[(&str, u32)]) {
    let player = player(app);
    for &(name, count) in cards {
        let world = app.world_mut();
        let definition = world
            .query_filtered::<(Entity, &Name), (With<Card>, With<Limit>)>()
            .iter(world)
            .find(|(_, definition)| definition.as_str() == name)
            .map(|(entity, _)| entity)
            .unwrap_or_else(|| panic!("カードの定義がある: {name}"));
        for _ in 0..count {
            app.world_mut()
                .commands()
                .entity(definition)
                .queue(Grant::new(player));
        }
    }
    app.world_mut().flush();
}

/// プレイヤーの点数表。
pub fn table_of(app: &mut App) -> ScoreTable {
    let world = app.world_mut();
    *world
        .query_filtered::<&ScoreTable, With<Player>>()
        .single(world)
        .unwrap()
}

/// デバフの定義と発動中のデバフをすべて消す(ダミー定義だけ・定義0個を確かめるテスト用)。
pub fn clear_debuffs(app: &mut App) {
    let world = app.world_mut();
    let old = world
        .query_filtered::<Entity, With<Debuff>>()
        .iter(world)
        .collect::<Vec<_>>();
    old.into_iter().for_each(|entity| {
        world.despawn(entity);
    });
}

/// 名前 `name` のデバフの定義の Entity。
pub fn debuff_definition(app: &mut App, name: &str) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<(Entity, &Name), (With<Debuff>, Without<ActiveDebuff>)>()
        .iter(world)
        .find(|(_, definition)| definition.as_str() == name)
        .map(|(entity, _)| entity)
        .unwrap_or_else(|| panic!("デバフの定義がある: {name}"))
}

/// 名前 `name` のデバフの定義を、戦闘中のデバフとして発動させる(`ApplyDebuff`)。
pub fn activate_debuff(app: &mut App, name: &str) {
    let definition = debuff_definition(app, name);
    app.world_mut()
        .commands()
        .entity(definition)
        .queue(ApplyDebuff);
    app.world_mut().flush();
}
