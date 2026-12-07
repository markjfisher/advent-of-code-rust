//! Gaussian elimination for linear equations with exact fractional coefficients.
//!
//! Each row is an augmented equation: variable coefficients followed by the
//! right-hand side. For example, `2*x + y = 7` becomes `[2, 1, 7]`.
//! Arithmetic uses [`Frac`]; intermediate numerators and denominators must fit
//! its `i64` representation. This is not an arbitrary-precision solver.

use crate::util::frac::Frac;

#[derive(Debug)]
pub enum Solution {
    /// One value per variable, in column order.
    Unique(Vec<Frac>),
    /// Every solution is `particular + t0*basis[0] + t1*basis[1] + ...`,
    /// where each `t` can be any rational number.
    Infinite {
        particular: Vec<Frac>,
        basis: Vec<Vec<Frac>>,
    },
    /// The equations contradict each other.
    Inconsistent,
}

/// Properties of a consistent system. Rank counts independent equations, not
/// individually fixed variables: `x + y = 5` has rank 1 but fixes neither value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolutionSummary {
    pub variables: usize,
    pub rank: usize,
    /// Number of independent parameters in the solution space (nullity).
    pub degrees_of_freedom: usize,
    /// Column indices whose values are identical in every solution.
    pub fixed_variables: Vec<usize>,
}

impl SolutionSummary {
    pub fn fixed_count(&self) -> usize {
        self.fixed_variables.len()
    }

    /// Includes both free variables and pivot variables that depend on them.
    pub fn varying_count(&self) -> usize {
        self.variables - self.fixed_count()
    }
}

impl Solution {
    /// Summarize a consistent solution space without retaining the reduced matrix.
    ///
    /// For a consistent system with `m` input equations, `m - summary.rank`
    /// equations were redundant. The original row count is not stored here.
    /// `None` means there is no solution; `Inconsistent` does not retain enough
    /// information to recover the matrix's rank or number of variables.
    pub fn summary(&self) -> Option<SolutionSummary> {
        let (variables, degrees_of_freedom) = match self {
            Self::Unique(values) => (values.len(), 0),
            Self::Infinite { particular, basis } => (particular.len(), basis.len()),
            Self::Inconsistent => return None,
        };
        Some(SolutionSummary {
            variables,
            rank: variables - degrees_of_freedom,
            degrees_of_freedom,
            fixed_variables: (0..variables)
                .filter(|&variable| self.fixed_value(variable).is_some())
                .collect(),
        })
    }

    /// Returns a variable's value only if it is the same in every solution.
    /// Returns `None` for a free/dependent variable, an invalid index, or an
    /// inconsistent system.
    pub fn fixed_value(&self, variable: usize) -> Option<Frac> {
        match self {
            Self::Unique(values) => values.get(variable).copied(),
            Self::Infinite { particular, basis } => {
                let value = *particular.get(variable)?;
                basis
                    .iter()
                    .all(|direction| direction[variable].is_zero())
                    .then_some(value)
            }
            Self::Inconsistent => None,
        }
    }
}

/// Solve an augmented matrix with `variables` coefficient columns and one RHS
/// column. Any number of equations is allowed, including zero.
///
/// Uses Gauss-Jordan elimination: choose a nonzero pivot, normalize its row,
/// then eliminate that variable from every other row.
///
/// Panics if a row does not contain exactly `variables + 1` entries.
///
/// ```
/// use aoc::util::{frac::Frac, gauss::solve};
///
/// // x + y = 5; x - y = 1.
/// let equations: Vec<Vec<Frac>> = [[1, 1, 5], [1, -1, 1]]
///     .into_iter()
///     .map(|row| row.into_iter().map(Frac::from_i64).collect())
///     .collect();
/// let result = solve(&equations, 2);
/// assert_eq!(result.fixed_value(0).unwrap().to_i64(), 3);
/// assert_eq!(result.fixed_value(1).unwrap().to_i64(), 2);
/// ```
pub fn solve(equations: &[Vec<Frac>], variables: usize) -> Solution {
    assert!(
        equations.iter().all(|row| row.len() == variables + 1),
        "Each equation must have one coefficient per variable and one RHS"
    );
    solve_many(equations, variables, 1).remove(0)
}

/// Solve several right-hand sides with one elimination of the shared coefficients.
/// Rows contain `variables` coefficients followed by `rhs_count` RHS entries.
/// Returns one independently classified solution per RHS, in input order.
/// A contradiction in one RHS does not invalidate the others.
///
/// Panics if `rhs_count` is zero or any row has the wrong length.
/// For example, `[1, 1, 5, 8]` represents `a+b=5` in the first system and
/// `a+b=8` in the second; these systems have separate variable values.
pub fn solve_many(equations: &[Vec<Frac>], variables: usize, rhs_count: usize) -> Vec<Solution> {
    assert!(rhs_count > 0, "At least one RHS is required");
    assert!(
        equations
            .iter()
            .all(|row| row.len() == variables + rhs_count),
        "Each equation must have one coefficient per variable and rhs_count RHS entries"
    );
    let mut rows = equations.to_vec();
    let mut pivots = Vec::new();

    for column in 0..variables {
        let pivot_row = pivots.len();
        let Some(found) = (pivot_row..rows.len()).find(|&r| !rows[r][column].is_zero()) else {
            // No pivot: this column represents a free variable.
            continue;
        };
        rows.swap(pivot_row, found);

        let divisor = rows[pivot_row][column];
        for entry in &mut rows[pivot_row][column..] {
            *entry = *entry / divisor;
        }

        // A separate copy makes the pivot readable while other rows are mutated.
        let pivot = rows[pivot_row].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let factor = row[column];
            if r == pivot_row || factor.is_zero() {
                continue;
            }
            for c in column..variables + rhs_count {
                row[c] = row[c] - factor * pivot[c];
            }
        }
        pivots.push(column);
    }

    // Increase each free variable by one, adjusting pivot variables so that
    // all equations still hold. These directions describe every solution.
    let mut basis = Vec::new();
    for free in (0..variables).filter(|column| !pivots.contains(column)) {
        let mut direction = vec![Frac::zero(); variables];
        direction[free] = Frac::from_i64(1);
        for (r, &column) in pivots.iter().enumerate() {
            direction[column] = Frac::zero() - rows[r][free];
        }
        basis.push(direction);
    }
    (variables..variables + rhs_count)
        .map(|rhs| {
            // A zero coefficient row may contradict some RHSs but not others.
            if rows
                .iter()
                .any(|row| row[..variables].iter().all(Frac::is_zero) && !row[rhs].is_zero())
            {
                return Solution::Inconsistent;
            }
            // Set free variables to zero to obtain a particular solution for this RHS.
            let mut particular = vec![Frac::zero(); variables];
            for (r, &column) in pivots.iter().enumerate() {
                particular[column] = rows[r][rhs];
            }
            if pivots.len() == variables {
                Solution::Unique(particular)
            } else {
                // The nullspace is shared by all RHSs; only the particular values differ.
                Solution::Infinite {
                    particular,
                    basis: basis.clone(),
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix<const N: usize>(rows: &[[i64; N]]) -> Vec<Vec<Frac>> {
        rows.iter()
            .map(|row| row.iter().copied().map(Frac::from_i64).collect())
            .collect()
    }

    fn assert_values(actual: &[Frac], expected: &[Frac]) {
        assert_eq!(actual.len(), expected.len());
        for (&a, &b) in actual.iter().zip(expected) {
            assert!((a - b).is_zero(), "Expected {b:?}, got {a:?}");
        }
    }

    #[test]
    fn multiple_rhs_unique_with_pivot_swap() {
        // Coefficients require a row swap. RHSs yield (1/2,1/2), (2,2), (-1,0).
        let equations = matrix(&[[0, 2, 1, 4, 0], [3, 1, 2, 8, -3]]);
        let results = solve_many(&equations, 2, 3);
        let expected = [
            vec![Frac::new(1, 2), Frac::new(1, 2)],
            vec![Frac::from_i64(2), Frac::from_i64(2)],
            vec![Frac::from_i64(-1), Frac::zero()],
        ];
        assert_eq!(results.len(), 3);
        for (rhs, (result, expected)) in results.iter().zip(&expected).enumerate() {
            let Solution::Unique(values) = result else {
                panic!("Expected unique solution")
            };
            assert_values(values, expected);
            let single: Vec<_> = equations
                .iter()
                .map(|row| vec![row[0], row[1], row[2 + rhs]])
                .collect();
            let Solution::Unique(independent) = solve(&single, 2) else {
                panic!("Expected unique solution")
            };
            assert_values(values, &independent);
        }
    }

    #[test]
    fn multiple_rhs_classifies_consistency_independently() {
        let results = solve_many(&matrix(&[[1, 1, 5, 5], [2, 2, 10, 11]]), 2, 2);
        assert_eq!(results.len(), 2);
        let Solution::Infinite { particular, basis } = &results[0] else {
            panic!("Expected infinite solutions")
        };
        assert_values(particular, &matrix(&[[5, 0]])[0]);
        assert_values(&basis[0], &matrix(&[[-1, 1]])[0]);
        assert!(matches!(results[1], Solution::Inconsistent));
    }

    #[test]
    fn multiple_rhs_shares_nullspace_but_has_different_particular_values() {
        let results = solve_many(&matrix(&[[0, 2, 4, 6, 10]]), 3, 2);
        for (result, value) in results.iter().zip([3, 5]) {
            let Solution::Infinite { particular, basis } = result else {
                panic!("Expected infinite solutions")
            };
            assert_values(particular, &matrix(&[[0, value, 0]])[0]);
            assert_eq!(basis.len(), 2);
            assert_values(&basis[0], &matrix(&[[1, 0, 0]])[0]);
            assert_values(&basis[1], &matrix(&[[0, -2, 1]])[0]);
        }
    }

    #[test]
    fn multiple_rhs_empty_systems() {
        let results = solve_many(&[], 2, 3);
        assert_eq!(results.len(), 3);
        for result in results {
            assert_eq!(result.summary().unwrap().degrees_of_freedom, 2);
        }
        let results = solve_many(&matrix(&[[0, 1]]), 0, 2);
        assert!(matches!(&results[0], Solution::Unique(values) if values.is_empty()));
        assert!(matches!(results[1], Solution::Inconsistent));
    }

    #[test]
    #[should_panic(expected = "At least one RHS is required")]
    fn rejects_zero_rhs() {
        solve_many(&[], 2, 0);
    }

    #[test]
    #[should_panic(expected = "rhs_count RHS entries")]
    fn rejects_malformed_multiple_rhs_rows() {
        solve_many(&matrix(&[[1, 2, 3]]), 2, 2);
    }

    #[test]
    fn summary_distinguishes_rank_fixed_values_and_freedom() {
        // x=y=7, while a+b=14: three independent equations, two fixed
        // variables, two varying variables, but only ONE degree of freedom.
        // Choosing a also determines b; they cannot vary independently.
        let equations = matrix(&[
            [2, 0, -1, -1, 0],
            [0, 2, -1, -1, 0],
            [0, 1, 0, 0, 7],
            [0, 2, 0, 0, 14], // Redundant: twice the preceding equation.
        ]);
        let summary = solve(&equations, 4).summary().unwrap();
        assert_eq!(
            summary,
            SolutionSummary {
                variables: 4,
                rank: 3,
                degrees_of_freedom: 1,
                fixed_variables: vec![0, 1],
            }
        );
        assert_eq!(summary.fixed_count(), 2);
        assert_eq!(summary.varying_count(), 2);
        assert_eq!(equations.len() - summary.rank, 1);
    }

    #[test]
    fn summary_of_unique_solution() {
        let summary = solve(&matrix(&[[1, 1, 5], [1, -1, 1]]), 2)
            .summary()
            .unwrap();
        assert_eq!(summary.rank, 2);
        assert_eq!(summary.degrees_of_freedom, 0);
        assert_eq!(summary.fixed_variables, vec![0, 1]);
        assert_eq!(summary.varying_count(), 0);
    }

    #[test]
    fn summary_of_unconstrained_and_empty_systems() {
        let summary = solve(&[], 3).summary().unwrap();
        assert_eq!(summary.variables, 3);
        assert_eq!(summary.rank, 0);
        assert_eq!(summary.degrees_of_freedom, 3);
        assert_eq!(summary.fixed_count(), 0);
        assert_eq!(summary.varying_count(), 3);

        let summary = solve(&[], 0).summary().unwrap();
        assert_eq!(summary.variables, 0);
        assert_eq!(summary.rank, 0);
        assert_eq!(summary.degrees_of_freedom, 0);
        assert_eq!(summary.fixed_count(), 0);
        assert_eq!(summary.varying_count(), 0);
    }

    #[test]
    fn inconsistent_system_has_no_solution_space_summary() {
        assert!(solve(&matrix(&[[1, 1], [1, 2]]), 1).summary().is_none());
    }

    #[test]
    fn unique_solution_with_row_swap_and_fraction() {
        let equations = matrix(&[[0, 2, 1], [3, 1, 2]]);
        let Solution::Unique(values) = solve(&equations, 2) else {
            panic!("Expected unique solution")
        };
        assert_values(&values, &[Frac::new(1, 2), Frac::new(1, 2)]);
    }

    #[test]
    fn combines_equations_that_have_multiple_unknowns() {
        // 2*x = a+b; 2*y = a+b; y = 7. The endpoints remain free,
        // but combining the first two equations establishes x = y = 7.
        let result = solve(
            &matrix(&[[2, 0, -1, -1, 0], [0, 2, -1, -1, 0], [0, 1, 0, 0, 7]]),
            4,
        );
        assert!(matches!(result, Solution::Infinite { .. }));
        assert_eq!(result.fixed_value(0).unwrap().to_i64(), 7);
        assert_eq!(result.fixed_value(1).unwrap().to_i64(), 7);
        assert!(result.fixed_value(2).is_none());
        assert!(result.fixed_value(3).is_none());
        assert!(result.fixed_value(4).is_none());
    }

    #[test]
    fn redundant_equations_do_not_prevent_unique_solution() {
        // x + y = 5
        // 2x + 2y = 10
        // x - y = 1
        // 0x + 0y = 0
        // from equations 1 and 3: 2x = 6 => x = 3, and 2y = 4 => y = 2
        let result = solve(&matrix(&[[1, 1, 5], [2, 2, 10], [1, -1, 1], [0, 0, 0]]), 2);
        assert!(matches!(result, Solution::Unique(_)));
        assert_eq!(result.fixed_value(0).unwrap().to_i64(), 3);
        assert_eq!(result.fixed_value(1).unwrap().to_i64(), 2);
    }

    #[test]
    fn contradictory_equations() {
        let result = solve(&matrix(&[[1, 1, 5], [2, 2, 11]]), 2);
        assert!(matches!(result, Solution::Inconsistent));
        assert!(result.fixed_value(0).is_none());
    }

    #[test]
    fn free_variable_before_pivot_and_multiple_basis_vectors() {
        let equations = matrix(&[[0, 2, 4, -2, 6]]);
        let Solution::Infinite { particular, basis } = solve(&equations, 4) else {
            panic!("Expected free variables")
        };
        assert_values(&particular, &matrix(&[[0, 3, 0, 0]])[0]);
        let expected = matrix(&[[1, 0, 0, 0], [0, -2, 1, 0], [0, 1, 0, 1]]);
        assert_eq!(basis.len(), expected.len());
        for (actual, expected) in basis.iter().zip(&expected) {
            assert_values(actual, expected);
        }
    }

    #[test]
    fn fractional_input_coefficients() {
        let equations = vec![vec![Frac::new(1, 3), Frac::new(-2, 5)]];
        let result = solve(&equations, 1);
        assert_values(&[result.fixed_value(0).unwrap()], &[Frac::new(-6, 5)]);
    }

    #[test]
    fn no_equations_leaves_all_variables_free() {
        let Solution::Infinite { particular, basis } = solve(&[], 2) else {
            panic!("Expected free variables")
        };
        assert_values(&particular, &[Frac::zero(), Frac::zero()]);
        assert_eq!(basis.len(), 2);
        assert_values(&basis[0], &matrix(&[[1, 0]])[0]);
        assert_values(&basis[1], &matrix(&[[0, 1]])[0]);
    }

    #[test]
    fn zero_variables() {
        assert!(matches!(solve(&[], 0), Solution::Unique(values) if values.is_empty()));
        assert!(matches!(solve(&matrix(&[[0]]), 0), Solution::Unique(values) if values.is_empty()));
        assert!(matches!(solve(&matrix(&[[1]]), 0), Solution::Inconsistent));
    }

    #[test]
    #[should_panic(expected = "Each equation must have one coefficient per variable and one RHS")]
    fn rejects_malformed_rows() {
        solve(&matrix(&[[1, 2]]), 2);
    }
}
