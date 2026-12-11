use itertools::Itertools;
use num_traits::{Num, Zero};
use std::fmt::{Debug, Display};
use std::iter::Sum;
use std::ops::{Add, Div, Index, Mul, Neg};

/// A single equation `params[0] * x0 + params[1] * x1 + ... = result`.
///
/// The coefficients are scalars of type `T`, but the result can be any type `R` that can be
/// added and scaled by `T` (e.g. a `Vector`). Solving such a set solves every component of
/// `R` at once, as they share the same coefficients.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LinearEquation<const D: usize, T, R = T> {
    params: [T; D],
    result: R,
    param_length: usize,
}

impl<const D: usize, T, R> Debug for LinearEquation<D, T, R>
where
    T: Display,
    R: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LinearEquation [")?;
        for ix in 0..self.param_length {
            if ix > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", self.params[ix])?;
        }
        write!(f, "] = {:?}", self.result)
    }
}

impl<const D: usize, T, R> LinearEquation<D, T, R> {
    pub fn new(parameters: &[T], result: R) -> Self
    where
        T: Zero + Copy,
    {
        assert!(
            parameters.len() <= D,
            "Cannot create an equation with more that {} parameters, but was {}",
            D,
            parameters.len()
        );

        let mut param_array = [T::zero(); D];
        param_array[0..parameters.len()].clone_from_slice(parameters);
        Self { params: param_array, result, param_length: parameters.len() }
    }
}

#[derive(Clone)]
pub struct LinearEquationSet<const D: usize, T, R = T> {
    equations: Vec<LinearEquation<D, T, R>>,
    param_length: usize,
}

impl<const D: usize, T, R> Debug for LinearEquationSet<D, T, R>
where
    T: Display,
    R: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "LinearEquationSet: {{")?;
        for eq in &self.equations {
            writeln!(f, "  {:?}", eq)?;
        }
        writeln!(f, "}}")
    }
}

impl<const D: usize, T, R> LinearEquationSet<D, T, R> {
    pub fn new(equations: Vec<LinearEquation<D, T, R>>) -> Self {
        assert!(
            !equations.is_empty(),
            "Should have at least 1 equation to make a set"
        );

        let param_length = equations[0].param_length;
        assert!(
            equations.iter().all(|v| v.param_length == param_length),
            "All equations in a set should have the same number of parameters"
        );

        Self { equations, param_length }
    }

    /// Based on https://en.wikipedia.org/wiki/Gaussian_elimination
    /// Returns a list of indices, indicating which columns are free to set.
    /// For a set of equations that solve to a single solution, the free set should be empty.
    pub fn gaussian_elimination(&mut self) -> Vec<usize>
    where
        T: Num + Neg<Output = T> + Copy,
        R: Add<Output = R> + Mul<T, Output = R> + Div<T, Output = R> + Copy,
    {
        let mut free = Vec::new();
        let mut top_row_ix = 0;

        for column in 0..self.param_length {
            if let Some((row_ix, _)) = self
                .equations
                .iter()
                .enumerate()
                .skip(top_row_ix)
                .find(|(_, eq)| !eq.params[column].is_zero())
            {
                if top_row_ix != row_ix {
                    self.equations.swap(top_row_ix, row_ix);
                }

                // SAFETY: The top row can never become higher than the row index, so it's always safe
                let top_eq = unsafe { self.equations.get_unchecked_mut(top_row_ix) };

                // Now normalize the equation found, such that we are sure the column is a 1
                let div = top_eq.params[column];
                for pix in 0..self.param_length {
                    top_eq.params[pix] = top_eq.params[pix] / div;
                }
                top_eq.result = top_eq.result / div;

                let top_eq = *top_eq;

                // Now for all the other columns, subtract this until the columns becomes zero
                self.equations.iter_mut().enumerate().for_each(|(eq_ix, eq)| {
                    // Skipping rows that are already zero in this column keeps sparse systems fast
                    if eq_ix != top_row_ix && !eq.params[column].is_zero() {
                        let times = eq.params[column].neg();
                        for pix in 0..self.param_length {
                            eq.params[pix] = eq.params[pix] + times * top_eq.params[pix]
                        }
                        eq.result = eq.result + top_eq.result * times;
                    }
                });

                // Increment the top row for the next row
                top_row_ix += 1;
            } else {
                // There were no equations (left) on this column, so this one is free and we just continue
                free.push(column);
            }
        }

        free
    }

    /// Solves for a single variable (by column index). Returns `None` when its value is not
    /// uniquely determined by the equations, i.e. it is free itself or depends on a free one.
    /// Other variables may well be underdetermined; that doesn't matter for this one.
    pub fn solve_for(&self, column: usize) -> Option<R>
    where
        T: Num + Neg<Output = T> + Copy,
        R: Add<Output = R> + Mul<T, Output = R> + Div<T, Output = R> + Copy,
    {
        let mut eq_set = self.clone();
        let free = eq_set.gaussian_elimination();
        if free.contains(&column) {
            return None;
        }

        // Pivot rows end up in column order, skipping the free columns.
        let row = column - free.iter().filter(|&&f| f < column).count();
        let equation = &eq_set.equations[row];
        free.iter()
            .all(|&f| equation.params[f].is_zero())
            .then_some(equation.result)
    }
}

impl<const D: usize, T> LinearEquationSet<D, T> {
    /// Only available when the result is a scalar, as the free variables get values of the
    /// same type as the results.
    pub fn solve_many<G, I>(&self, generator: G) -> impl Iterator<Item = Vec<T>>
    where
        G: Fn(usize) -> I,
        I: Iterator<Item = T> + Clone,
        T: Num + Neg<Output = T> + Copy + Sum<T> + Display,
    {
        let mut eq_set = self.clone();
        let free = eq_set.gaussian_elimination();

        free.iter()
            .map(|&column| generator(column).map(move |v| (column, v)))
            .multi_cartesian_product()
            .map(move |free_vars| {
                eq_set
                    .equations
                    .iter()
                    .map(|equation| {
                        equation.result
                            - free_vars
                                .iter()
                                .map(|&(column, free_val)| equation.params[column] * free_val)
                                .sum::<T>()
                    })
                    .chain(free_vars.iter().map(|&(_, val)| val))
                    .collect()
            })
    }
}

impl<const D: usize, T, R> Index<usize> for LinearEquationSet<D, T, R> {
    type Output = LinearEquation<D, T, R>;

    fn index(&self, index: usize) -> &Self::Output { self.equations.get(index).unwrap() }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_gaussian() {
        let mut eq_set = LinearEquationSet::<3, f64>::new(vec![
            LinearEquation::new(&[2., 1., -1.], 8.),
            LinearEquation::new(&[-3., -1., 2.], -11.),
            LinearEquation::new(&[-2., 1., 2.], -3.),
        ]);
        let free = eq_set.gaussian_elimination();
        assert!(free.is_empty());
        assert_eq!(LinearEquation::new(&[1., 0., 0.], 2.), eq_set[0]);
        assert_eq!(LinearEquation::new(&[0., 1., 0.], 3.), eq_set[1]);
        assert_eq!(LinearEquation::new(&[0., 0., 1.], -1.), eq_set[2]);
    }

    #[test]
    fn test_solve_for() {
        // a + b = 3, c = 5 (twice, to have a redundant row): a and b are underdetermined
        let eq_set = LinearEquationSet::<3, f64>::new(vec![
            LinearEquation::new(&[1., 1., 0.], 3.),
            LinearEquation::new(&[0., 0., 1.], 5.),
            LinearEquation::new(&[0., 0., 2.], 10.),
        ]);
        assert_eq!(None, eq_set.solve_for(0)); // Depends on the free b
        assert_eq!(None, eq_set.solve_for(1)); // Free itself
        assert_eq!(Some(5.), eq_set.solve_for(2)); // Comes after a free column
    }

    #[test]
    fn test_solve_for_vector() {
        use crate::geometry::Vector;
        // Same system as above, but solving two axes at once
        let eq_set = LinearEquationSet::<3, f64, Vector<2, f64>>::new(vec![
            LinearEquation::new(&[1., 1., 0.], Vector { coords: [3., 4.] }),
            LinearEquation::new(&[0., 0., 1.], Vector { coords: [5., -1.] }),
            LinearEquation::new(&[0., 0., 2.], Vector { coords: [10., -2.] }),
        ]);
        assert_eq!(None, eq_set.solve_for(0));
        assert_eq!(None, eq_set.solve_for(1));
        assert_eq!(Some(Vector { coords: [5., -1.] }), eq_set.solve_for(2));
    }
}
