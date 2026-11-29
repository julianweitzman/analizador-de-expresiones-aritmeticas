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
        self.operaciones(Self::factor, |tipo| match tipo {
            TipoToken::Por => Some(TipoDeOperacion::Multiplicacion),
            TipoToken::Dividido => Some(TipoDeOperacion::Division),
            _ => None,
        })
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

