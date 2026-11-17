use crate::game_state_storage::{GameStateStorage, NaiveGameStateStorage};
use crate::interfaces::{
    Evaluation, GameResult, GameState, Placement, Player, PlayerID, TicTacToeReferee,
};
use anyhow;
use std::iter::Iterator;
use std::num::NonZero;

type DepthRaw = u8;
type DepthT = NonZero<DepthRaw>;

const DEFEAT: f32 = -1.0;
const VICTORY: f32 = 1.0;
const DRAW: f32 = 0.0;

#[derive(Debug, Clone)]
struct GetEvaluationsArgs {
    self_id: PlayerID,
    other_id: PlayerID,
    max_depth: DepthT,
}

#[allow(dead_code)]
pub struct MinMaxPlayer<'player> {
    max_depth: DepthT,
    other_id: PlayerID,
    game_state_storage: NaiveGameStateStorage<GameState, Evaluation, DepthT>,
    referee: &'player dyn TicTacToeReferee,
    self_id: PlayerID,
}

fn get_maximum(evaluations: &Evaluation) -> f32 {
    let max = evaluations
        .iter_2d()
        .map(|(_, val)| val)
        .reduce(|accum, val| if accum > val { accum } else { val })
        .unwrap();
    *max
}

impl<'player> MinMaxPlayer<'player> {
    pub fn new<T>(
        max_depth: T,
        other_id: PlayerID,
        game_state_storage: NaiveGameStateStorage<GameState, Evaluation, DepthT>,
        referee: &'player dyn TicTacToeReferee,
        self_id: PlayerID,
    ) -> anyhow::Result<Self>
    where
        DepthRaw: TryFrom<T>,
        T: std::fmt::Display + Clone + Copy,
    {
        // let max_depth = max_depth.into();
        let max_depth = DepthRaw::try_from(max_depth).ok().and_then(DepthT::new).ok_or_else(|| {
            anyhow::anyhow!(
                "Lookahead must be a non-zero value that fits in a u8. Got: {max_depth}"
            )
        })?;
        Ok(Self {
            max_depth,
            other_id,
            game_state_storage,
            referee,
            self_id,
        })
    }

    fn get_evaluations(
        &mut self,
        board: &mut GameState,
        args: &GetEvaluationsArgs,
    ) -> Evaluation {
        if let Some(evaluations) =
            self.game_state_storage.get_payload(board, args.max_depth)
        {
            return evaluations.to_owned();
        }
        let evaluations = match args.max_depth {
            DepthT::MIN => self.get_evaluations_1(board, args),
            _ => self.get_evaluations_n(board, args),
        };
        self.game_state_storage.register_game_state(
            board,
            evaluations.clone(),
            args.max_depth,
        );
        evaluations
    }

    fn to_placement(evaluations: &Evaluation) -> Placement {
        let max = get_maximum(evaluations);
        if max == DEFEAT {
            println!("Sure defeat detected. Using default placements.");
            return Placement::new(
                evaluations.get_number_of_rows(),
                evaluations.get_number_of_columns(),
                1.0_f32,
            );
        }

        let mut placements = Placement::new_from_existing(evaluations, 0.0_f32);
        for (pp, eval) in evaluations.iter_2d() {
            // Direct comparsion is fine as float value was taken from the
            // evaluations array.
            #[allow(clippy::float_cmp)]
            if *eval == max {
                placements[pp] = 1.0;
            }
        }
        placements
    }

    fn get_evaluations_1(
        &mut self,
        board: &GameState,
        args: &GetEvaluationsArgs,
    ) -> Evaluation {
        let mut evaluation = Evaluation::new(
            board.get_number_of_rows(),
            board.get_number_of_columns(),
            DEFEAT,
        );
        let mut temporary_board = board.clone();

        for (pp, old_board_val) in board.iter_2d() {
            let move_result =
                self.referee
                    .receive_move(&mut temporary_board, pp, args.self_id);
            evaluation[pp] = match move_result {
                GameResult::Defeat | GameResult::IllegalMove => DEFEAT,
                GameResult::Victory => VICTORY,
                GameResult::Draw | GameResult::Undecided => DRAW,
            };
            temporary_board[pp] = *old_board_val;
        }
        evaluation
    }

    fn get_evaluations_n(
        &mut self,
        board: &GameState,
        args: &GetEvaluationsArgs,
    ) -> Evaluation {
        let mut evaluation = Evaluation::new(
            board.get_number_of_rows(),
            board.get_number_of_columns(),
            DEFEAT,
        );
        let mut temporary_board = board.clone();

        for (pp, old_board_val) in board.iter_2d() {
            let move_result =
                self.referee
                    .receive_move(&mut temporary_board, pp, args.self_id);
            evaluation[pp] = match move_result {
                GameResult::Defeat | GameResult::IllegalMove => DEFEAT,
                GameResult::Victory => VICTORY,
                GameResult::Draw => DRAW,
                GameResult::Undecided => {
                    let raw = args.max_depth.get();
                    let decr = DepthT::new(raw - 1).expect(
                        "At this point, raw depth must be greater than 1. Got: {raw}",
                    );
                    let pass_down_args = GetEvaluationsArgs {
                        other_id: args.self_id,
                        self_id: args.other_id,
                        max_depth: decr,
                    };
                    let pp_evaluations =
                        self.get_evaluations(&mut temporary_board, &pass_down_args);
                    -get_maximum(&pp_evaluations)
                }
            };
            temporary_board[pp] = *old_board_val;
        }

        if args.max_depth == self.max_depth {
            println!("{evaluation:?}");
        }
        evaluation
    }
}

impl Player for MinMaxPlayer<'_> {
    fn do_move(&mut self, board: &GameState) -> Placement {
        let mut board = board.clone();
        let args = GetEvaluationsArgs {
            self_id: self.self_id,
            other_id: self.other_id,
            max_depth: self.max_depth,
        };
        let evaluations = self.get_evaluations(&mut board, &args);
        Self::to_placement(&evaluations)
    }

    fn get_id(&self) -> PlayerID {
        self.self_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state_storage::NaiveGameStateStorage;
    use crate::referee::*;
    use rstest::*;

    #[rstest]
    // direct winning moves
    #[case(GameState::new_with_values(
        [
            [None, Some(1), None, None, None],
            [None, Some(0), None, None, None],
            [None, None, Some(0), None, Some(0)],
            [None, Some(0), None, None, Some(1)],
            [None, Some(1), None, None, Some(1)],
        ]
    ).unwrap(),
        Placement::new_with_values([
            [1.0_f32, 0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 0.0],
        ]).unwrap(),
        DepthT::new(1).unwrap()
    )]
    // indirect winning moves
    #[case(GameState::new_with_values(
            [
                [None, None, Some(0), Some(1)],
                [None, Some(1), None, None],
                [Some(0), None, None, None],
                [Some(1), None, None, None]
            ],

        ).unwrap(),
        Placement::new_with_values([
            [1.0_f32, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ]).unwrap(),
        DepthT::new(3).unwrap()
    )]
    fn correct_moves_are_found(
        #[case] board: GameState,
        #[case] expected: Placement,
        #[case] lookahead: DepthT,
    ) {
        let winning_length = 3_u8;
        let other_id = 1;
        let self_id = 0;
        let game_state_storage = NaiveGameStateStorage::new();

        let mut referee = NaiveReferee::new(winning_length);
        let mut player = MinMaxPlayer {
            max_depth: lookahead,
            self_id,
            other_id,
            game_state_storage,
            referee: &mut referee,
        };

        let result = player.do_move(&board);
        assert_eq!(result, expected);
    }
}
