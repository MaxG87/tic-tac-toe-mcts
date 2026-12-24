use crate::interfaces::{BoardSizeT, PointPlacement};
use anyhow::Context;
use std::collections::HashSet;
use std::ops::IndexMut;
use std::{
    iter::{Iterator, zip},
    ops::Index,
};

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Board<T> {
    nrows: u16,
    ncolumns: u16,
    #[allow(clippy::struct_field_names)]
    board: Vec<T>,
}

impl<T: std::marker::Copy> Board<T> {
    pub fn new<U: Into<T>>(nrows: u16, ncolumns: u16, initial_value: U) -> Self {
        let nelems = usize::from(nrows) * usize::from(ncolumns);
        let board = vec![initial_value.into(); nelems];
        Board {
            nrows,
            ncolumns,
            board,
        }
    }

    pub fn new_from_existing<U: std::marker::Copy>(
        board: &Board<U>,
        initial_value: T,
    ) -> Self {
        let nrows = board.get_number_of_rows();
        let ncolumns = board.get_number_of_columns();
        let nelems = usize::from(nrows) * usize::from(ncolumns);
        let board = vec![initial_value; nelems];
        Board {
            nrows,
            ncolumns,
            board,
        }
    }

    /// Creates a new `Board` from a rectangular matrix of values.
    ///
    /// Each element is converted into the internal type `T` via `Into<T>`.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Any row is empty.
    /// - Rows have differing lengths.
    /// - The number of rows or columns exceeds `u16::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use tic_tac_toe_mcts::board::Board;
    /// let values = vec![
    ///     vec![1, 2],
    ///     vec![3, 4],
    /// ];
    /// let board = Board::<i32>::new_with_values(values).unwrap();
    /// ()
    /// ```
    #[allow(dead_code)]
    pub fn new_with_values<Matrix, Row, U>(values: Matrix) -> anyhow::Result<Self>
    where
        U: Into<T> + std::marker::Copy,
        Matrix: AsRef<[Row]>,
        Row: AsRef<[U]>,
    {
        let ncolumns = values
            .as_ref()
            .iter()
            .map(|row| row.as_ref().len())
            .collect::<HashSet<_>>();

        if ncolumns.contains(&0) {
            anyhow::bail!("All rows must be bigger than 0!")
        } else if ncolumns.len() > 1 {
            anyhow::bail!("Not all rows are of same length!")
        }
        let ncolumns = match ncolumns.into_iter().next() {
            None => anyhow::bail!("Provided values matrix has no rows!"),
            Some(val) => u16::try_from(val)
                .context("Number of columns too big. Must fit in u16!")?,
        };

        let board = values
            .as_ref()
            .iter()
            .flat_map(|row| row.as_ref().iter())
            .copied()
            .map(U::into)
            .collect::<Vec<T>>();
        let nrows = u16::try_from(values.as_ref().len())
            .context("Number of rows too big. Must fit in u16!")?;
        if nrows == 0 {
            anyhow::bail!("Number of rows must be greater than 0!");
        }
        Board::new_with_board(nrows, ncolumns, board)
    }

    /// Creates a new `Board` from given dimensions and a flat list of values.
    ///
    /// # Arguments
    ///
    /// * `nrows` - Number of rows.
    /// * `ncolumns` - Number of columns.
    /// * `board` - Flattened vector of board values, row-major order.
    ///
    /// # Errors
    ///
    /// Returns an error if the number of elements in `board` does not match `nrows × ncolumns`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use tic_tac_toe_mcts::board::Board;
    /// let board = vec![1, 2, 3, 4];
    /// let board = Board::<i32>::new_with_board(2, 2, board).unwrap();
    /// ()
    /// ```
    #[allow(dead_code)]
    pub fn new_with_board(
        nrows: BoardSizeT,
        ncolumns: BoardSizeT,
        board: impl Into<Vec<T>>,
    ) -> anyhow::Result<Self> {
        let board = board.into();
        let expected_size = usize::from(nrows) * usize::from(ncolumns);
        if board.len() != expected_size {
            anyhow::bail!(
                "Board size mismatch. Expected {expected_size} elements, got {}",
                board.len()
            );
        }
        Ok(Board {
            nrows,
            ncolumns,
            board,
        })
    }

    #[must_use]
    pub fn get_number_of_rows(&self) -> BoardSizeT {
        self.nrows
    }

    #[must_use]
    pub fn get_number_of_columns(&self) -> BoardSizeT {
        self.ncolumns
    }

    pub fn iter_2d(&self) -> impl Iterator<Item = (PointPlacement, &T)> {
        let ncolumns = usize::from(self.ncolumns);
        self.board.iter().enumerate().map(move |(index, val)| {
            let row = index / ncolumns;
            let column = index % ncolumns;

            debug_assert!(
                BoardSizeT::try_from(row).is_ok(),
                "Row index {row} too large to fit into BoardSizeT"
            );
            debug_assert!(
                BoardSizeT::try_from(column).is_ok(),
                "Column index {column} too large to fit into BoardSizeT"
            );

            #[allow(clippy::cast_possible_truncation)]
            let pp = PointPlacement {
                row: row as BoardSizeT,
                column: column as BoardSizeT,
            };
            (pp, val)
        })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.board.iter()
    }
    pub fn into_iter_2d(self) -> impl Iterator<Item = (PointPlacement, T)> {
        let ncolumns = usize::from(self.ncolumns);
        self.board.into_iter().enumerate().map(move |(index, val)| {
            let row = index / ncolumns;
            let column = index % ncolumns;

            debug_assert!(
                BoardSizeT::try_from(row).is_ok(),
                "Row index {row} too large to fit into BoardSizeT"
            );
            debug_assert!(
                BoardSizeT::try_from(column).is_ok(),
                "Column index {column} too large to fit into BoardSizeT"
            );

            #[allow(clippy::cast_possible_truncation)]
            let pp = PointPlacement {
                row: row as BoardSizeT,
                column: column as BoardSizeT,
            };
            (pp, val)
        })
    }

    pub fn joint_iter_2d<'a, U>(
        &'a self,
        board2: &'a Board<U>,
    ) -> impl Iterator<Item = (PointPlacement, &'a T, &'a U)>
    where
        U: std::marker::Copy + 'a,
        T: 'a,
    {
        zip(self.iter_2d(), board2.iter_2d()).map(|(lhs, rhs)| (lhs.0, lhs.1, rhs.1))
    }

    pub fn joint_into_iter_2d<U: Copy>(
        self,
        board2: Board<U>,
    ) -> impl Iterator<Item = (PointPlacement, T, U)> {
        zip(self.into_iter_2d(), board2.into_iter_2d())
            .map(|(lhs, rhs)| (lhs.0, lhs.1, rhs.1))
    }

    fn to_index(&self, pp: PointPlacement) -> usize {
        usize::from(pp.row) * usize::from(self.ncolumns) + usize::from(pp.column)
    }
}

impl<T: std::marker::Copy> Index<PointPlacement> for Board<T> {
    type Output = T;

    fn index(&self, index: PointPlacement) -> &Self::Output {
        let index = self.to_index(index);
        &self.board[index]
    }
}

impl<T: std::marker::Copy> IndexMut<PointPlacement> for Board<T> {
    fn index_mut(&mut self, index: PointPlacement) -> &mut Self::Output {
        let index = self.to_index(index);
        &mut self.board[index]
    }
}

impl<T: std::marker::Copy + std::fmt::Display> std::fmt::Display for Board<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.nrows {
            for column in 0..(self.ncolumns - 1) {
                let pp = PointPlacement { row, column };
                write!(f, "{}", self[pp])?;
            }

            let pp = PointPlacement {
                row,
                column: (self.ncolumns - 1),
            };
            writeln!(f, "{}", self[pp])?;
        }
        std::fmt::Result::Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interfaces::BoardStateEntry;
    use rstest::*;

    type GameState = Board<BoardStateEntry>;

    #[rstest]
    #[case(5, 5)]
    #[case(3, 3)]
    #[case(5, 10)]
    #[case(31, 11)]
    fn test_basic_board_workflow(#[case] nrows: u16, #[case] ncolumns: u16) {
        let mut board = GameState::new(nrows, ncolumns, None);
        let pp_min = PointPlacement { row: 0, column: 0 };
        let pp_max = PointPlacement {
            row: nrows - 1,
            column: ncolumns - 1,
        };
        assert!(board[pp_min].is_free());
        assert!(board[pp_max].is_free());
        board[pp_min] = Some(0).into();
        board[pp_max] = Some(1).into();
        assert!(board[pp_min].is_taken());
        assert!(board[pp_max].is_taken());
    }

    #[rstest]
    #[case(vec![vec![Some(0), Some(0), Some(0)], vec![Some(1), Some(1), Some(1), Some(1)]])]
    #[case(vec![])]
    #[case(vec![vec![], vec![]])]
    fn test_new_with_values_rejects_invalid_input(
        #[case] values: Vec<Vec<Option<u16>>>,
    ) {
        let result = GameState::new_with_values(values);
        assert!(result.is_err());
    }

    #[rstest]
    #[rstest]
    #[case(5, 5)]
    #[case(3, 3)]
    #[case(5, 10)]
    #[case(31, 11)]
    fn test_iter_2d(#[case] nrows: u16, #[case] ncolumns: u16) {
        let mut board = GameState::new(nrows, ncolumns, None);
        // [[0, 1, 2], [3, 4, 5], [6, 7, 8]]
        for row in 0..nrows {
            for column in 0..ncolumns {
                let val = row * ncolumns + column;
                let pp = PointPlacement { row, column };
                board[pp] = Some(val).into();
            }
        }
        let mut result_iter = board.iter_2d();
        for row in 0..nrows {
            for column in 0..ncolumns {
                let pp = PointPlacement { row, column };
                let expected_val = Some(row * ncolumns + column).into();
                let result = result_iter.next().unwrap();
                assert_eq!(result, (pp, &expected_val));
            }
        }
        assert_eq!(result_iter.next(), None);
    }

    #[rstest]
    #[case(5, 5)]
    #[case(3, 3)]
    #[case(5, 10)]
    #[case(31, 11)]
    fn test_into_iter_2d(#[case] nrows: u16, #[case] ncolumns: u16) {
        let mut board = GameState::new(nrows, ncolumns, None);
        // [[0, 1, 2], [3, 4, 5], [6, 7, 8]]
        for row in 0..nrows {
            for column in 0..ncolumns {
                let val = row * ncolumns + column;
                let pp = PointPlacement { row, column };
                board[pp] = Some(val).into();
            }
        }
        let mut result_iter = board.into_iter_2d();
        for row in 0..nrows {
            for column in 0..ncolumns {
                let pp = PointPlacement { row, column };
                let expected_val = Some(row * ncolumns + column).into();
                let result = result_iter.next().unwrap();
                assert_eq!(result, (pp, expected_val));
            }
        }
        assert_eq!(result_iter.next(), None);
    }

    #[rstest]
    #[case(5, 5)]
    #[case(3, 3)]
    #[case(5, 10)]
    #[case(31, 11)]
    fn test_joint_iter_2d_arrays(#[case] nrows: u16, #[case] ncolumns: u16) {
        let mut board = GameState::new(nrows, ncolumns, None);
        let mut board2 = GameState::new(nrows, ncolumns, None);
        // [[0, 1, 2], [3, 4, 5], [6, 7, 8]]
        for row in 0..nrows {
            for column in 0..ncolumns {
                let val = row * ncolumns + column;
                let val2 = nrows * ncolumns - 1 - val;
                let pp = PointPlacement { row, column };
                board[pp] = Some(val).into();
                board2[pp] = Some(val2).into();
            }
        }
        let mut result = board.joint_into_iter_2d(board2);

        for row in 0..nrows {
            for column in 0..ncolumns {
                let pp = PointPlacement { row, column };
                let expected_val = row * ncolumns + column;
                let expected_val2 = nrows * ncolumns - 1 - expected_val;

                assert_eq!(
                    result.next().unwrap(),
                    (pp, Some(expected_val).into(), Some(expected_val2).into())
                );
            }
        }
        assert_eq!(result.next(), None);
    }
}
