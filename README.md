# Analizador de expresiones aritméticas

Calculadora de terminal escrita en Rust. Convierte una expresión en tokens, construye un árbol de sintaxis abstracta (AST) y lo evalúa respetando la precedencia de las operaciones y los paréntesis.

## Requisitos

- Rust con soporte para la edición 2024 y Cargo.
- Git, si vas a clonar el repositorio.

El proyecto no utiliza dependencias externas.

## Inicio rápido

```bash
git clone https://github.com/julianweitzman/analizador-de-expresiones-aritmeticas.git
cd analizador-de-expresiones-aritmeticas
cargo run
```

Escribe una expresión y pulsa Enter:

```text
Ingresa una expresión aritmética: 2 + 3 * 4
Resultado: 14
```

El programa procesa una línea y termina. También puedes pasar la expresión por la entrada estándar:

```bash
printf '%s\n' '(2 + 3) * 4' | cargo run --quiet
```

Para compilar una versión optimizada:

```bash
cargo build --release
```

El ejecutable se genera en `target/release/analizador-de-expresiones-aritmeticas` (con extensión `.exe` en Windows).

## Sintaxis admitida

Acepta números enteros y decimales con punto, espacios en blanco, paréntesis anidados y estos operadores:

| Operadores | Operación | Prioridad | Agrupación |
| --- | --- | --- | --- |
| `^` | Potenciación | Alta | De derecha a izquierda |
| `*`, `/` | Multiplicación y división | Media | De izquierda a derecha |
| `+`, `-` | Suma y resta | Baja | De izquierda a derecha |

Los paréntesis permiten cambiar el orden de evaluación.

| Expresión | Resultado |
| --- | --- |
| `2 + 3 * 4` | `14` |
| `(2 + 3) * 4` | `20` |
| `2 ^ 3 ^ 2` | `512` |
| `8 - 3 - 1` | `4` |
| `2.5 * 4` | `10` |

### Limitaciones

- No admite signos unarios: para expresar un valor negativo, utiliza una resta como `(0 - 2)`.
- No admite multiplicación implícita (`2(3 + 4)`), variables, funciones ni notación científica (`1e3`).
- Los cálculos usan `f64`, por lo que pueden tener errores de redondeo. La división por cero y otras operaciones sin resultado real pueden devolver `inf` o `NaN`; no se reportan como errores de análisis.

## Errores

Las entradas vacías o incompletas, los caracteres no admitidos, los números inválidos y los errores de sintaxis producen un mensaje con el prefijo `Error:` y un código de salida distinto de cero. Por ejemplo, `(2 + 3` produce:

```text
Error: Falta cerrar el paréntesis de la posición 0.
```

Las posiciones se cuentan desde cero. En un intervalo `inicio..fin`, el extremo final queda excluido.

## Uso como biblioteca

La función pública `calcular` recibe una expresión y devuelve `Result<f64, String>`:

```rust
use analizador_de_expresiones_aritmeticas::calcular;

fn main() -> Result<(), String> {
    let resultado = calcular("(2 + 3) * 4")?;
    assert_eq!(resultado, 20.0);
    Ok(())
}
```

## Pruebas y estructura

Ejecuta las pruebas con:

```bash
cargo test
```

Las pruebas actuales verifican el análisis de literales, la precedencia, la agrupación de operaciones, los paréntesis anidados y el rechazo de entradas incompletas o tokens inesperados.

- [`src/main.rs`](src/main.rs): lectura de la entrada, presentación del resultado y código de salida.
- [`src/lib.rs`](src/lib.rs): función `calcular` y conversión de errores en mensajes.
- [`src/lexer.rs`](src/lexer.rs): conversión del texto en tokens.
- [`src/parser.rs`](src/parser.rs): construcción y evaluación del AST, y pruebas del parser.
