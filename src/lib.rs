//! Componentes del analizador de expresiones aritméticas.

pub mod lexer;
pub mod parser;

/// Analiza una expresión aritmética y devuelve su resultado.
pub fn calcular(expresion: &str) -> Result<f64, String> {
    use lexer::ErrorLexer;
    use parser::ErrorParser;

    let tokens = lexer::Lexer::new(expresion.as_bytes())
        .prosesar()
        .map_err(|error| {
            match error {
                ErrorLexer::CaracterNoAscii => "La expresión contiene un carácter no ASCII.",
                ErrorLexer::CaracterNoReconocido => {
                    "La expresión contiene un carácter no reconocido."
                }
                ErrorLexer::LiteralInvalido => "La expresión contiene un número inválido.",
                ErrorLexer::FinDeEntrada => "La expresión está incompleta.",
            }
            .to_string()
        })?;

    let arbol = parser::Paser::new(tokens)
        .procesar()
        .map_err(|error| match error {
            ErrorParser::FinDeEntrada => "La expresión está vacía o incompleta.".to_string(),
            ErrorParser::TokenInesperado { inicio, fin } => {
                format!("Token inesperado en las posiciones {inicio}..{fin}.")
            }
            ErrorParser::FaltaCerrarParentesis { apertura } => {
                format!("Falta cerrar el paréntesis de la posición {apertura}.")
            }
        })?;

    Ok(arbol.calcular())
}
