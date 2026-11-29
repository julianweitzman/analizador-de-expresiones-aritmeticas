use std::io::{self, Write};
use std::process::ExitCode;

fn ejecutar() -> Result<(), String> {
    print!("Ingresa una expresión aritmética: ");
    io::stdout()
        .flush()
        .map_err(|error| format!("No se pudo mostrar la solicitud: {error}"))?;

    let mut expresion = String::new();
    io::stdin()
        .read_line(&mut expresion)
        .map_err(|error| format!("No se pudo leer la expresión: {error}"))?;

    let resultado = analizador_de_expresiones_aritmeticas::calcular(&expresion)?;
    println!("Resultado: {resultado}");
    Ok(())
}

fn main() -> ExitCode {
    match ejecutar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
