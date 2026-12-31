use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use tic_tac_toe_mcts::interfaces::GameState;

fn bench_board_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("board/new_with_values");
    for (rows, columns) in [(3, 3), (7, 7), (19, 19), (100, 4)] {
        let values = vec![vec![None::<u16>; columns]; rows];
        group.bench_with_input(
            BenchmarkId::new("rectangular", format!("{rows}x{columns}")),
            &values,
            |b, values| {
                b.iter(|| {
                    black_box(GameState::new_with_values(black_box(values)).unwrap())
                });
            },
        );
    }
    let invalid = vec![vec![None::<u16>; 7], vec![None; 6]];
    group.bench_function("unequal_rows", |b| {
        b.iter(|| black_box(GameState::new_with_values(black_box(&invalid)).is_err()));
    });
    group.finish();
}

criterion_group!(benches, bench_board_construction);
criterion_main!(benches);
