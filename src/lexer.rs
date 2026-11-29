//! Análisis léxico: convierte el texto de entrada en tokens.

pub(crate) enum ErrorLexer {
    CaracterNoAscii,
    CaracterNoReconocido,
    LiteralInvalido,
    FinDeEntrada,
}
pub(crate) enum TipoToken {
    Literal(f64),
    Mas,
    Menos,
    Por,
    Dividido,
    Elevado,
    AbroParantecis,
    CierroParentecis,
}

pub(crate) struct Token {
    pub(crate) inicio: usize,
    pub(crate) fin: usize,
    pub(crate) tipo: TipoToken,
}

pub(crate) struct Lexer<'src> {
    sourse: &'src [u8],
    ptr: usize,
}

impl<'src> Lexer<'src> {
    pub(crate) fn new(sourse: &'src [u8]) -> Self {
        Self { sourse, ptr: 0 }
    }

    fn get_caracter(&self) -> Option<u8> {
        self.sourse.get(self.ptr).copied()
    }

    fn get_token_actual(&self) -> Result<Token, ErrorLexer> {
        let inicio = self.ptr;
        let mut fin = inicio + 1;

        let caracter = self.get_caracter().ok_or(ErrorLexer::FinDeEntrada)?;
        if !caracter.is_ascii() {
            return Err(ErrorLexer::CaracterNoAscii);
        }

        let tipo = match caracter {
            b'+' => TipoToken::Mas,
            b'-' => TipoToken::Menos,
            b'*' => TipoToken::Por,
            b'/' => TipoToken::Dividido,
            b'^' => TipoToken::Elevado,
            b'(' => TipoToken::AbroParantecis,
            b')' => TipoToken::CierroParentecis,
            b'0'..=b'9' | b'.' => {
                while let Some(&siguiente) = self.sourse.get(fin) {
                    if !siguiente.is_ascii_digit() && siguiente != b'.' {
                        break;
                    }
                    fin += 1;
                }
                let texto = std::str::from_utf8(&self.sourse[inicio..fin])
                    .map_err(|_| ErrorLexer::LiteralInvalido)?;
                let valor = texto.parse().map_err(|_| ErrorLexer::LiteralInvalido)?;
                TipoToken::Literal(valor)
            }
            _ => return Err(ErrorLexer::CaracterNoReconocido),
        };

        Ok(Token { inicio, fin, tipo })
    }

    fn avanzar(&mut self) -> Result<Token, ErrorLexer> {
        while let Some(caracter) = self.get_caracter() {
            if !caracter.is_ascii_whitespace() {
                break;
            }
            self.ptr += 1;
        }
        let token: Token = self.get_token_actual()?;
        self.ptr = token.fin;
        Ok(token)
    }

    pub(crate) fn prosesar(mut self) -> Result<Vec<Token>, ErrorLexer> {
        let mut tokens: Vec<Token> = vec![];

        loop {
            let token_result: Result<Token, ErrorLexer> = self.avanzar();
            match token_result {
                Ok(token) => {
                    tokens.push(token);
                    continue;
                }
                Err(ErrorLexer::FinDeEntrada) => return Ok(tokens),
                Err(error) => return Err(error),
            }
        }
    }
}
