use crate::game::components::{
    Active, Board, GameOver, Hold, Kind, Matrix, Mino, Next, Player, Position, Rotation,
};
use crate::game::resources::{CommandInput, GameRule};
use crate::game::rules::{cell_symbol, mino_cells};
use bevy::prelude::*;

pub(crate) fn render_system(
    mut input: ResMut<CommandInput>,
    rule: Res<GameRule>,
    board_query: Query<(&Player, &Matrix, Option<&GameOver>), With<Board>>,
    active_query: Query<(&Player, &Kind, &Position, &Rotation), (With<Mino>, With<Active>)>,
    next_query: Query<(&Player, &Kind, &Next), With<Mino>>,
    hold_query: Query<(&Player, &Kind), (With<Mino>, With<Hold>)>,
) {
    print!("\x1B[2J\x1B[1;1H");

    for (player, matrix, game_over) in &board_query {
        let mut view = matrix.cells.clone();
        if let Some((_, kind, position, rotation)) = active_query
            .iter()
            .find(|(owner, _, _, _)| owner == &player)
        {
            for (dx, dy, cell) in mino_cells(kind.mino, rotation.direction) {
                let x = position.x + dx;
                let y = position.y + dy;
                if let Some(index) = matrix.index(x, y) {
                    view[index] += cell;
                }
            }
        }

        let hold = hold_query
            .iter()
            .find(|(owner, _)| owner == &player)
            .map_or("-".to_string(), |(_, kind)| kind.mino.to_string());

        let mut next = next_query
            .iter()
            .filter(|(owner, _, _)| owner == &player)
            .collect::<Vec<_>>();
        next.sort_by_key(|(_, _, next)| next.order);
        let next = next
            .iter()
            .take(rule.next_visible_count)
            .map(|(_, kind, _)| kind.mino.to_string())
            .collect::<Vec<_>>()
            .join(" ");

        println!("Tetrogue CUI");
        println!("Hold: {hold}    Next: {next}");
        println!("+{}+", "-".repeat(matrix.width()));
        for y in rule.board_hidden_height..matrix.height() {
            print!("|");
            for x in 0..matrix.width() {
                let cell = view[(y, x)];
                let ch = cell_symbol(cell);
                print!("{ch}");
            }
            println!("|");
        }
        println!("+{}+", "-".repeat(matrix.width()));

        if game_over.is_some() {
            println!("Game Over. Type x to quit.");
        }
    }

    input.clear();
}
