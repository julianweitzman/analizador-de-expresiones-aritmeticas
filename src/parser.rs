use crate::lexer::Token;

enum AST<'ast> {
    Literal(f64),
    OperacionBinario { tipo: TipoDeOperacion, derecha: &'ast AST, izquierda: &'ast AST }
}

enum TipoDeOperacion {
    Suma,
    Resta,
    Multiplicacion,
    Division,
}


struct Paser {
    tokens: Vec<Token>,
}

impl Paser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }
}
