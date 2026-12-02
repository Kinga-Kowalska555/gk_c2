use std::collections::TryReserveError;
use std::io;

// 6(a)
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("nieprawidłowy rozmiar siatki {width}×{height}")]
    InvalidDimensions { width: usize, height: usize },

    #[error("nie można zarezerwować pamięci dla siatki: {0}")]
    Allocation(#[from] TryReserveError),

    #[error("współrzędne ({x}, {y}) są poza siatką {width}×{height}")]
    OutOfBounds {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },

    #[error("nieznany znak {symbol:?} w wierszu {line}, kolumnie {column}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },

    #[error("wiersz {line} ma {actual} znaków, oczekiwano {expected}")]
    UnevenRows {
        line: usize,
        expected: usize,
        actual: usize,
    },

    #[error("wzorzec jest pusty")]
    EmptyPattern,

    #[error(
        "wzorzec {pattern_width}×{pattern_height} nie mieści się w siatce {width}×{height} od pozycji ({x}, {y})"
    )]
    PatternDoesNotFit {
        x: usize,
        y: usize,
        pattern_width: usize,
        pattern_height: usize,
        width: usize,
        height: usize,
    },

    #[error("błąd wejścia/wyjścia: {0}")]
    IoError(#[from] io::Error),

    #[error("przekroczono maksymalny numer pokolenia")]
    GenerationOverflow,
}

// 6(b)
#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn unknown_symbol_message_includes_row_and_column() {
        let error = Error::UnknownSymbol {
            symbol: '?',
            line: 2,
            column: 3,
        };
        assert_eq!(
            error.to_string(),
            "nieznany znak '?' w wierszu 2, kolumnie 3"
        );
    }

    #[test]
    fn io_conversion_preserves_the_original_error() {
        let error = Error::from(io::Error::from(io::ErrorKind::NotFound));
        let Error::IoError(cause) = &error else {
            panic!("oczekiwano błędu wejścia/wyjścia");
        };
        assert_eq!(cause.kind(), io::ErrorKind::NotFound);
        assert!(error.source().is_some());
    }

    #[test]
    fn allocation_conversion_preserves_the_original_error() {
        let cause = Vec::<u8>::new()
            .try_reserve_exact(usize::MAX)
            .expect_err("rozmiar przekracza zakres dostępny dla wektora");
        let error = Error::from(cause);
        assert!(matches!(error, Error::Allocation(_)));
        assert!(error.source().is_some());
    }
}
