use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use tic_tac_toe_mcts::interfaces;
use tic_tac_toe_mcts::interfaces::{GameState, PointPlacement};

#[allow(unused_imports)]
#[path = "../src/game_state_storage.rs"]
mod game_state_storage;
use game_state_storage::{GameStateStorage, NaiveGameStateStorage};

fn bench_storage(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_state_storage");
    for size in [3, 7, 19] {
        let board = GameState::new(size, size, None);
        let mut other = board.clone();
        other[PointPlacement { row: 0, column: 0 }] = Some(1).into();
        let mut storage = NaiveGameStateStorage::new();
        storage.register_game_state(&board, 10u16, 2u8);
        for (scenario, key, depth) in [
            ("existing_deeper", &board, 3),
            ("existing_shallower", &board, 1),
            ("new", &other, 2),
        ] {
            let mut check = storage.clone();
            check.register_game_state(key, 20, depth);
            assert_eq!(
                check.get_payload(key, depth),
                Some(if scenario == "existing_shallower" {
                    &10
                } else {
                    &20
                })
            );
            group.bench_with_input(
                BenchmarkId::new(scenario, size),
                &(key, depth),
                |b, &(key, depth)| {
                    b.iter_batched(
                        || storage.clone(),
                        |mut storage| {
                            storage.register_game_state(
                                black_box(key),
                                black_box(20),
                                black_box(depth),
                            );
                            black_box(storage);
                        },
                        BatchSize::SmallInput,
                    );
                },
            );
        }
    }
    group.finish();
}

criterion_group!(benches, bench_storage);
criterion_main!(benches);
