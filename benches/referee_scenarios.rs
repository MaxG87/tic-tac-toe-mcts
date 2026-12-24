use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use tic_tac_toe_mcts::interfaces::{
    GameResult, GameState, PointPlacement, TicTacToeReferee,
};
use tic_tac_toe_mcts::referee::{FasterRefereeV1, NaiveReferee};

struct Scenario {
    name: &'static str,
    board: GameState,
    placement: PointPlacement,
    winning_length: u16,
    expected: GameResult,
}

fn scenarios() -> Vec<Scenario> {
    let mut midgame = GameState::new(7, 7, None);
    for (row, column, player) in [
        (0, 0, 0),
        (0, 1, 1),
        (1, 1, 0),
        (1, 2, 1),
        (2, 3, 0),
        (3, 3, 1),
        (4, 4, 0),
        (5, 5, 1),
    ] {
        midgame[PointPlacement { row, column }] = Some(player).into();
    }

    vec![
        Scenario {
            name: "empty_7x7_center",
            board: GameState::new(7, 7, None),
            placement: PointPlacement { row: 3, column: 3 },
            winning_length: 4,
            expected: GameResult::Undecided,
        },
        Scenario {
            name: "empty_7x7_corner",
            board: GameState::new(7, 7, None),
            placement: PointPlacement { row: 0, column: 0 },
            winning_length: 4,
            expected: GameResult::Undecided,
        },
        Scenario {
            name: "midgame_7x7",
            board: midgame,
            placement: PointPlacement { row: 3, column: 4 },
            winning_length: 4,
            expected: GameResult::Undecided,
        },
        Scenario {
            name: "winning_diagonal_7x7",
            board: GameState::new_with_values([
                [Some(0), None, None, None, None, None, None],
                [None, Some(0), None, None, None, None, None],
                [None, None, Some(0), None, None, None, None],
                [None, None, None, None, None, None, None],
                [None, None, None, None, None, None, None],
                [None, None, None, None, None, None, None],
                [None, None, None, None, None, None, None],
            ])
            .unwrap(),
            placement: PointPlacement { row: 3, column: 3 },
            winning_length: 4,
            expected: GameResult::Victory,
        },
        Scenario {
            name: "draw_3x3",
            board: GameState::new_with_values([
                [Some(0), Some(1), Some(0)],
                [Some(0), Some(1), Some(1)],
                [Some(1), Some(0), None],
            ])
            .unwrap(),
            placement: PointPlacement { row: 2, column: 2 },
            winning_length: 3,
            expected: GameResult::Draw,
        },
        Scenario {
            name: "empty_19x19_center",
            board: GameState::new(19, 19, None),
            placement: PointPlacement { row: 9, column: 9 },
            winning_length: 5,
            expected: GameResult::Undecided,
        },
        Scenario {
            name: "occupied_7x7",
            board: GameState::new(7, 7, Some(1)),
            placement: PointPlacement { row: 3, column: 3 },
            winning_length: 4,
            expected: GameResult::IllegalMove,
        },
    ]
}

fn bench_referee<R: TicTacToeReferee>(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    name: &str,
    referee: &R,
    scenario: &Scenario,
) {
    let mut board = scenario.board.clone();
    assert_eq!(
        referee.receive_move(&mut board, scenario.placement, 0),
        scenario.expected
    );
    board = scenario.board.clone();
    group.bench_with_input(BenchmarkId::new(name, scenario.name), scenario, |b, s| {
        b.iter(|| {
            let result = referee.receive_move(
                black_box(&mut board),
                black_box(s.placement),
                black_box(0),
            );
            black_box(result);
            if s.expected != GameResult::IllegalMove {
                board[s.placement] = None.into();
            }
        });
    });
}

fn bench_referees(c: &mut Criterion) {
    let mut group = c.benchmark_group("referee");
    for scenario in &scenarios() {
        bench_referee(
            &mut group,
            "naive",
            &NaiveReferee::new(scenario.winning_length),
            scenario,
        );
        bench_referee(
            &mut group,
            "faster_v1",
            &FasterRefereeV1::new(scenario.winning_length),
            scenario,
        );
    }
    group.finish();
}

criterion_group!(benches, bench_referees);
criterion_main!(benches);
