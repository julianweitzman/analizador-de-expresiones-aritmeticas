//! Análisis léxico: convierte el texto de entrada en tokens.

enum ErrorLexer {
    CaracterNoAscii,
    CaracterNoReconocido,
    LiteralInvalido,
    FinDeEntrada,
}
enum TipoToken {
    Literal(f64),
    Mas,
    Menos,
    Por,
    Dividido,
    AbroParantecis,
    CierroParentecis,
}

struct Token {
    inicio: usize,
    fin: usize,
    tipo: TipoToken,
}

struct Lexer<'src> {
    sourse: &'src [u8],
    ptr: usize,
}

impl<'src> Lexer<'src> {
    fn new(sourse: &'src [u8]) -> Self {
        Self { sourse, ptr: 0 }
    }

    fn get_caracter(&self) -> Option<u8> {
        self.sourse.get(self.ptr).copied()
    }
}
