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
    Potenciacion,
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

    pub(crate) fn procesar(mut self) -> Result<AST, ErrorParser> {
        let arbol = self.expresion()?;
        if let Some(token) = self.tokens.get(self.index) {
            return Err(ErrorParser::TokenInesperado {
                inicio: token.inicio,
                fin: token.fin,
            });
        }
        Ok(arbol)
    }

    fn expresion(&mut self) -> Result<AST, ErrorParser> {
        self.operaciones(Self::termino, |tipo| match tipo {
            TipoToken::Mas => Some(TipoDeOperacion::Suma),
            TipoToken::Menos => Some(TipoDeOperacion::Resta),
            _ => None,
        })
    }

    fn termino(&mut self) -> Result<AST, ErrorParser> {
        self.operaciones(Self::potencia, |tipo| match tipo {
            TipoToken::Por => Some(TipoDeOperacion::Multiplicacion),
            TipoToken::Dividido => Some(TipoDeOperacion::Division),
            _ => None,
        })
    }

    // La recursión a la derecha interpreta 2 ^ 3 ^ 2 como 2 ^ (3 ^ 2).
    fn potencia(&mut self) -> Result<AST, ErrorParser> {
        let izquierda = self.factor()?;
        if matches!(
            self.tokens.get(self.index).map(|token| &token.tipo),
            Some(TipoToken::Elevado)
        ) {
            self.index += 1;
            let derecha = self.potencia()?;
            return Ok(AST::OperacionBinario {
                tipo: TipoDeOperacion::Potenciacion,
                izquierda: Box::new(izquierda),
                derecha: Box::new(derecha),
            });
        }
        Ok(izquierda)
    }

    // Agrupa de izquierda a derecha las operaciones de un mismo nivel.
    fn operaciones(
        &mut self,
        leer_operando: fn(&mut Self) -> Result<AST, ErrorParser>,
        reconocer_operador: fn(&TipoToken) -> Option<TipoDeOperacion>,
    ) -> Result<AST, ErrorParser> {
        let mut izquierda = leer_operando(self)?;
        while let Some(tipo) = self
            .tokens
            .get(self.index)
            .and_then(|token| reconocer_operador(&token.tipo))
        {
            self.index += 1;
            let derecha = leer_operando(self)?;
            izquierda = AST::OperacionBinario {
                tipo,
                izquierda: Box::new(izquierda),
                derecha: Box::new(derecha),
            };
        }
        Ok(izquierda)
    }

    fn factor(&mut self) -> Result<AST, ErrorParser> {
        let token = self
            .tokens
            .get(self.index)
            .ok_or(ErrorParser::FinDeEntrada)?;
        match &token.tipo {
            TipoToken::Literal(valor) => {
                let arbol = AST::Literal(*valor);
                self.index += 1;
                Ok(arbol)
            }
            TipoToken::AbroParantecis => {
                let apertura = token.inicio;
                self.index += 1;
                let arbol = self.expresion()?;
                match self.tokens.get(self.index).map(|token| &token.tipo) {
                    Some(TipoToken::CierroParentecis) => {
                        self.index += 1;
                        Ok(arbol)
                    }
                    _ => Err(ErrorParser::FaltaCerrarParentesis { apertura }),
                }
            }
            _ => Err(ErrorParser::TokenInesperado {
                inicio: token.inicio,
                fin: token.fin,
            }),
        }
    }
}

impl AST {
    pub(crate) fn calcular(&self) -> f64
    {
        match self {
            AST::Literal(valor) => *valor,
            AST::OperacionBinario { tipo, derecha, izquierda } => {
                let valor_izquierda: f64 = izquierda.calcular();
                let valor_deracha: f64 = derecha.calcular();

                match tipo {
                    TipoDeOperacion::Suma => valor_izquierda + valor_deracha,
                    TipoDeOperacion::Resta => valor_izquierda - valor_deracha,
                    TipoDeOperacion::Multiplicacion => valor_izquierda * valor_deracha,
                    TipoDeOperacion::Division => valor_izquierda / valor_deracha,
                    TipoDeOperacion::Potenciacion => valor_izquierda.powf(valor_deracha),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn analizar(texto: &str) -> Result<AST, ErrorParser> {
        let tokens = Lexer::new(texto.as_bytes())
            .prosesar()
            .unwrap_or_else(|_| panic!("Entrada léxica inválida: {texto}"));
        Paser::new(tokens).procesar()
    }

    fn literal(valor: f64) -> AST {
        AST::Literal(valor)
    }

    fn operacion(tipo: TipoDeOperacion, izquierda: AST, derecha: AST) -> AST {
        AST::OperacionBinario {
            tipo,
            izquierda: Box::new(izquierda),
            derecha: Box::new(derecha),
        }
    }

    #[test]
    fn reconoce_literal() {
        assert_eq!(analizar(" 2.5 "), Ok(literal(2.5)));
    }

    #[test]
    fn respeta_precedencia() {
        use TipoDeOperacion::*;
        assert_eq!(
            analizar("2 + 3 * 4"),
            Ok(operacion(
                Suma,
                literal(2.0),
                operacion(Multiplicacion, literal(3.0), literal(4.0)),
            ))
        );
        assert_eq!(
            analizar("2 * 3 + 4"),
            Ok(operacion(
                Suma,
                operacion(Multiplicacion, literal(2.0), literal(3.0)),
                literal(4.0),
            ))
        );
    }

    #[test]
    fn agrupa_operaciones_de_igual_prioridad_a_la_izquierda() {
        use TipoDeOperacion::*;
        assert_eq!(
            analizar("8 - 3 - 1"),
            Ok(operacion(
                Resta,
                operacion(Resta, literal(8.0), literal(3.0)),
                literal(1.0),
            ))
        );
        assert_eq!(
            analizar("8 / 2 * 3"),
            Ok(operacion(
                Multiplicacion,
                operacion(Division, literal(8.0), literal(2.0)),
                literal(3.0),
            ))
        );
    }

    #[test]
    fn reconoce_parentesis_anidados() {
        use TipoDeOperacion::*;
        assert_eq!(
            analizar("((2 + 3) * 4)"),
            Ok(operacion(
                Multiplicacion,
                operacion(Suma, literal(2.0), literal(3.0)),
                literal(4.0),
            ))
        );
    }

    #[test]
    fn rechaza_entradas_incompletas() {
        for texto in ["", "2 +", "2 *", "("] {
            assert_eq!(analizar(texto), Err(ErrorParser::FinDeEntrada), "{texto}");
        }
        assert_eq!(
            analizar("(2 + 3"),
            Err(ErrorParser::FaltaCerrarParentesis { apertura: 0 })
        );
    }

    #[test]
    fn rechaza_tokens_inesperados_o_sobrantes() {
        for (texto, inicio, fin) in [
            ("2 3", 2, 3),
            ("2)", 1, 2),
            ("()", 1, 2),
            ("2 + * 3", 4, 5),
            ("*2", 0, 1),
        ] {
            assert_eq!(
                analizar(texto),
                Err(ErrorParser::TokenInesperado { inicio, fin }),
                "{texto}"
            );
        }
    }
}
