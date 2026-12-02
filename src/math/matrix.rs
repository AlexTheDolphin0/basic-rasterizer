use std::array::from_fn;
use std::fmt::Display;
use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;

const MATRIX_DISPLAY_TYPE: MatrixDisplayType = MatrixDisplayType::BRACKET;

#[derive(Debug, Clone, Copy)]
pub struct Matrix<Type, const ROWS: usize, const COLUMNS: usize> {
    pub contents: [[Type; COLUMNS]; ROWS],
}

impl<Type, const ROWS: usize, const COLUMNS: usize> Matrix<Type, ROWS, COLUMNS> {
    pub fn new(contents: [[Type; COLUMNS]; ROWS]) -> Matrix<Type, ROWS, COLUMNS> {
        Matrix { contents }
    }
}

impl<LType, RType, OutputType, const ROWS: usize, const COLUMNS: usize>
    Add<Matrix<RType, ROWS, COLUMNS>> for Matrix<LType, ROWS, COLUMNS>
where
    LType: Add<RType, Output = OutputType> + Copy,
    RType: Copy,
{
    type Output = Matrix<OutputType, ROWS, COLUMNS>;
    fn add(self, rhs: Matrix<RType, ROWS, COLUMNS>) -> Self::Output {
        Matrix {
            contents: core::array::from_fn(|row| {
                core::array::from_fn(|column| {
                    self.contents[row][column] + rhs.contents[row][column]
                })
            }),
        }
    }
}

impl<LType, RType, OutputType, const ROWS: usize, const COLUMNS: usize>
    Sub<Matrix<RType, ROWS, COLUMNS>> for Matrix<LType, ROWS, COLUMNS>
where
    LType: Sub<RType, Output = OutputType> + Copy,
    RType: Copy,
{
    type Output = Matrix<OutputType, ROWS, COLUMNS>;
    fn sub(self, rhs: Matrix<RType, ROWS, COLUMNS>) -> Self::Output {
        Matrix {
            contents: core::array::from_fn(|row| {
                core::array::from_fn(|column| {
                    self.contents[row][column] - rhs.contents[row][column]
                })
            }),
        }
    }
}

impl<Type, const ROWS: usize, const COLUMNS: usize> Mul<Type> for Matrix<Type, ROWS, COLUMNS>
where
    Type: Mul<Type, Output = Type> + Copy,
{
    type Output = Matrix<Type, ROWS, COLUMNS>;
    fn mul(self, rhs: Type) -> Self::Output {
        Matrix {
            contents: core::array::from_fn(|row| {
                core::array::from_fn(|column| self.contents[row][column] * rhs)
            }),
        }
    }
}

impl<Type, const INPUT_ROWS: usize, const INPUT_COLUMNS: usize, const OUTPUT_COLUMNS: usize>
    Mul<Matrix<Type, INPUT_COLUMNS, OUTPUT_COLUMNS>> for Matrix<Type, INPUT_ROWS, INPUT_COLUMNS>
where
    Type: Add<Type, Output = Type> + Mul<Type, Output = Type> + Copy,
{
    type Output = Matrix<Type, INPUT_ROWS, OUTPUT_COLUMNS>;
    fn mul(self, rhs: Matrix<Type, INPUT_COLUMNS, OUTPUT_COLUMNS>) -> Self::Output {
        Matrix {
            contents: core::array::from_fn(|input_row| {
                core::array::from_fn(|output_column| {
                    let mut val = self.contents[input_row][0] * rhs.contents[0][output_column];
                    for input_column in 1..INPUT_ROWS {
                        val = val
                            + (self.contents[input_row][input_column]
                                * rhs.contents[input_column][output_column]);
                    }
                    val
                })
            }),
        }
    }
}

impl<Type, const ROWS: usize, const COLUMNS: usize> Display for Matrix<Type, ROWS, COLUMNS>
where
    Type: ToString,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match MATRIX_DISPLAY_TYPE {
            MatrixDisplayType::LIST => {
                let mut string = String::new();
                string += "[";
                for row in 0..ROWS {
                    if row != 0 {
                        string += ";";
                    }
                    for column in 0..COLUMNS {
                        if column != 0 {
                            string += ",";
                        }
                        string += &self.contents[row][column].to_string();
                    }
                }
                string += "]";
                write!(f, "{}", string)
            }

            MatrixDisplayType::BRACKET => {
                let strings: [[String; COLUMNS]; ROWS] = core::array::from_fn(|row| {
                    core::array::from_fn(|column| self.contents[row][column].to_string())
                });
                let column_widths: [usize; COLUMNS] = core::array::from_fn(|column| {
                    let mut max = 0;
                    for row in 0..ROWS {
                        if strings[row][column].len() > max {
                            max = strings[row][column].len();
                        }
                    }
                    max
                });
                let row_brackets: [(&str, &str); ROWS] = core::array::from_fn(|row| {
                    if ROWS == 1 {
                        ("[", "]")
                    } else {
                        if row == 0 {
                            ("⎡", "⎤")
                        } else if row == ROWS - 1 {
                            ("⎣", "⎦")
                        } else {
                            ("⎢", "⎥")
                        }
                    }
                });
                let mut string = String::new();
                for row in 0..ROWS {
                    string += row_brackets[row].0;
                    string += "  ";
                    for column in 0..COLUMNS {
                        string += &format!(
                            "{:^width$}  ",
                            strings[row][column],
                            width = column_widths[column]
                        );
                    }
                    string += row_brackets[row].1;
                    string += "\n";
                }
                write!(f, "{}", string)
            }
        }
    }
}

impl<Type, const ROWS: usize, const COLUMNS: usize> Neg for Matrix<Type, ROWS, COLUMNS>
where
    Type: Neg<Output = Type> + Copy,
{
    type Output = Self;
    fn neg(self) -> Self::Output {
        Matrix {
            contents: core::array::from_fn(|row| {
                core::array::from_fn(|column| -self.contents[row][column])
            }),
        }
    }
}

impl<Type, OtherType, const ROWS: usize, const COLUMNS: usize>
    PartialEq<Matrix<OtherType, ROWS, COLUMNS>> for Matrix<Type, ROWS, COLUMNS>
where
    Type: PartialEq<OtherType> + Copy,
{
    fn eq(&self, other: &Matrix<OtherType, ROWS, COLUMNS>) -> bool {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                if self.contents[row][column] != other.contents[row][column] {
                    return false;
                }
            }
        }
        true
    }
    fn ne(&self, other: &Matrix<OtherType, ROWS, COLUMNS>) -> bool {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                if self.contents[row][column] == other.contents[row][column] {
                    return false;
                }
            }
        }
        true
    }
}

enum MatrixDisplayType {
    LIST,
    BRACKET,
}

#[macro_export]
macro_rules! mat {
    () => {
        $crate::matrix::Matrix::new([[]])
    };
    ($elem:expr; $n:expr) => {
        $crate::math::matrix::Matrix::new([[$elem; $n]; $n])
    };
    ($elem:expr; $r:expr; $c:expr) => {
        $crate::math::matrix::Matrix::new([[$elem; $r]; $c])
    };
    ($($x:expr),+ $(,)?) => (
        $crate::math::matrix::Matrix::new([$($x),+])
    );
}
