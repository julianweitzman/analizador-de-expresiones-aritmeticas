//! Análisis sintáctico con precedencia de operaciones y paréntesis.

use crate::lexer::{TipoToken, Token};

#[derive(Debug, PartialEq)]
pub(crate) enum AST {
    Literal(f64),
    OperacionBinario {
        tipo: TipoDeOperacion,
        derecha: Box<AST>,
        izquierda: Box<AST>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum TipoDeOperacion {
    Suma,
    Resta,
    Multiplicacion,
    Division,
}

#[derive(Debug, PartialEq)]
pub(crate) enum ErrorParser {
    FinDeEntrada,
    TokenInesperado { inicio: usize, fin: usize },
    FaltaCerrarParentesis { apertura: usize },
}

pub(crate) struct Paser {
    tokens: Vec<Token>,
    index: usize,
}

impl Paser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, index: 0 }
    }

}
