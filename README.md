# gdm

> *Por homoj, de homoj* — Por humanos, de humanos.

gdm (nombre provisorio) es un lenguaje de programación con palabras clave en **esperanto**, escrito en Rust
como proyecto de aprendizaje: entender cómo funciona un lenguaje por dentro.

## Palabras clave

| gdm        | Significado                  | Equivale a |
|------------|------------------------------|------------|
| `estu`     | "que sea" (de *esti*, ser)   | `let`      |
| `funkcio`  | función                      | `fn`       |
| `redonu`   | "devolvé" (de *redoni*)      | `return`   |
| `se`       | si                           | `if`       |
| `alie`     | de otro modo                 | `else`     |
| `dum`      | mientras                     | `while`    |
| `vera`     | verdadero                    | `true`     |
| `malvera`  | falso (*mal-* = lo opuesto)  | `false`    |
| `nenio`    | nada                         | `null`     |
| `kaj`      | y                            | `and`      |
| `aŭ`       | o                            | `or`       |
| `ne`       | no                           | `not`      |
| `presu`    | "imprimí" (de *presi*)       | `print`    |

**Sistema x:** si no tenés teclado esperanto, podés escribir `cx gx hx jx sx ux`
en vez de `ĉ ĝ ĥ ĵ ŝ ŭ`. `cxiuj` y `ĉiuj` son el mismo nombre.

## Uso

```bash
cargo run                              # consola interactiva
cargo run -- ekzemploj/saluton.gdm    # ejecutar un archivo
cargo test                             # correr los tests
```

## Estado

- [x] Lexer (*leksilo*): texto → tokens
- [ ] Parser (*sintaksanalizilo*): tokens → árbol (AST)
- [ ] Intérprete (*interpretilo*): ejecutar el árbol
- [ ] Máquina virtual de bytecode

## Glosario del código

`leksilo` lexer · `tokeno` token · `eraro` error · `linio` línea ·
`signo` caracter · `vorto` palabra · `ŝlosilvorto` palabra clave ·
`antaŭeniri` avanzar · `rigardi` mirar · `aldoni` agregar · `ruli` ejecutar
