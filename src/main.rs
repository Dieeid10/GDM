// main.rs — Punto de entrada de gdm.
//
//   cargo run                            -> abre la consola interactiva (REPL)
//   cargo run -- ekzemploj/saluton.gdm   -> ejecuta un archivo
//
// Etapas: texto → Leksilo (tokens) → Sintaksanalizilo (AST) → Interpretilo (ejecución).
#![allow(dead_code)]

mod ast;
mod eraro;
mod interpretilo;
mod kolektoj;
mod lexer;
mod parser;
mod token;
mod valoro;

use ast::Ordono;
use eraro::Eraro;
use interpretilo::Interpretilo;
use lexer::Leksilo;
use parser::Sintaksanalizilo;
use std::io::{self, Write};
use std::{env, fs, process, thread};

/// Códigos de salida (convención de sysexits.h, la misma que usan muchos lenguajes).
const ELIRKODO_UZO: i32 = 64; // argumentos mal usados
const ELIRKODO_KODO: i32 = 65; // errores léxicos o sintácticos
const ELIRKODO_DOSIERO: i32 = 66; // no se pudo leer el archivo
const ELIRKODO_RULTEMPA: i32 = 70; // error en tiempo de ejecución

/// Punto de entrada del programa.
///
/// El intérprete es recursivo (cada llamada a función usa pila de Rust), así que
/// corre en un hilo con una pila grande: así las funciones recursivas pueden
/// llegar al límite de `maks_profundo` sin que el programa explote antes.
fn main() {
    let fadeno = thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(ĉefa)
        .expect("ne eblis krei fadenon");
    let kodo = fadeno.join().unwrap_or(ELIRKODO_RULTEMPA);
    process::exit(kodo);
}

/// Sin argumentos abre la consola interactiva; con un argumento ejecuta ese archivo.
/// "ĉefa" significa "principal".
fn ĉefa() -> i32 {
    let argumentoj: Vec<String> = env::args().collect();
    match argumentoj.len() {
        1 => {
            konzolo();
            0
        }
        2 => ruli_dosieron(&argumentoj[1]),
        _ => {
            eprintln!("Uzo: gdm [dosiero.gdm]");
            ELIRKODO_UZO
        }
    }
}

/// Convierte texto fuente en instrucciones: lexer + parser.
/// Devuelve todos los errores encontrados en cualquiera de las dos etapas.
/// "kompili" significa "compilar".
fn kompili(fonto: &str) -> Result<Vec<Ordono>, Vec<Eraro>> {
    let tokenoj = Leksilo::nova(fonto).skani()?;
    Sintaksanalizilo::nova(tokenoj).analizi()
}

fn montri_erarojn(eraroj: &[Eraro]) {
    for e in eraroj {
        eprintln!("{e}");
    }
}

/// Lee un archivo fuente y lo ejecuta.
fn ruli_dosieron(vojo: &str) -> i32 {
    let fonto = match fs::read_to_string(vojo) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Ne eblis legi '{vojo}': {e}");
            return ELIRKODO_DOSIERO;
        }
    };
    let ordonoj = match kompili(&fonto) {
        Ok(o) => o,
        Err(eraroj) => {
            montri_erarojn(&eraroj);
            return ELIRKODO_KODO;
        }
    };
    let mut interpretilo = Interpretilo::nova(io::stdout());
    match interpretilo.ruli(&ordonoj) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            ELIRKODO_RULTEMPA
        }
    }
}

/// Modo interactivo.
///
/// - Las variables y funciones se conservan entre líneas.
/// - Si escribís una expresión sola (`1 + 2`), muestra su valor.
/// - El `;` final es opcional.
/// - Si una línea abre un bloque `{` sin cerrarlo, sigue leyendo con `...`
///   hasta que se cierre. Así se pueden escribir `se`, `dum` y `funkcio`.
fn konzolo() {
    println!("gdm 0.1 — por homoj, de homoj. (Ctrl+D por eliri)");
    let mut interpretilo = Interpretilo::nova(io::stdout());
    let mut bufro = String::new(); // "bufro" = buffer
    let mut linio = String::new();
    loop {
        print!("{}", if bufro.is_empty() { "> " } else { "... " });
        io::stdout().flush().unwrap();
        linio.clear();
        if io::stdin().read_line(&mut linio).unwrap_or(0) == 0 {
            println!("\nĜis revido!");
            break;
        }
        bufro.push_str(&linio);
        if malfermitaj_vinktoj(&bufro) > 0 {
            continue; // bloque sin cerrar: seguir leyendo
        }
        let fonto = std::mem::take(&mut bufro);
        ruli_en_konzolo(&mut interpretilo, &fonto);
    }
}

/// Ejecuta lo escrito en la consola.
fn ruli_en_konzolo<W: Write>(interpretilo: &mut Interpretilo<W>, fonto: &str) {
    let fonto = fonto.trim_end();
    if fonto.trim().is_empty() {
        return;
    }
    // `;` opcional: si lo escrito no compila tal cual y no termina en `;`,
    // se prueba agregándolo en una línea nueva (así no queda adentro de un
    // comentario `//`). Se prueba primero sin agregar porque `se x { }` no
    // lleva `;`, pero `estu v = {}` sí.
    let ordonoj = match kompili(fonto) {
        Ok(o) => o,
        Err(eraroj) if fonto.ends_with(';') => return montri_erarojn(&eraroj),
        Err(_) => match kompili(&format!("{fonto}\n;")) {
            Ok(o) => o,
            Err(eraroj) => return montri_erarojn(&eraroj),
        },
    };

    // Una expresión sola: mostrar su valor (salvo `nenio`, para que llamar a
    // una función que solo imprime no muestre un "nenio" de más).
    if let [Ordono::EsprimoOrdono { esprimo, .. }] = ordonoj.as_slice() {
        match interpretilo.taksi(esprimo) {
            Ok(valoro::Valoro::Nenio) => {}
            Ok(v) => println!("{v}"),
            Err(e) => eprintln!("{e}"),
        }
        return;
    }
    if let Err(e) = interpretilo.ruli(&ordonoj) {
        eprintln!("{e}");
    }
}

/// Cuenta cuántas `{` quedaron sin cerrar, ignorando las que están dentro
/// de textos ("...") o comentarios (// ...).
/// "malfermitaj vinktoj" = "llaves abiertas".
fn malfermitaj_vinktoj(fonto: &str) -> i32 {
    let mut nombro = 0;
    let mut en_teksto = false;
    let mut signoj = fonto.chars().peekable();
    while let Some(c) = signoj.next() {
        if en_teksto {
            match c {
                '\\' => {
                    signoj.next(); // saltar el caracter escapado
                }
                '"' => en_teksto = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => en_teksto = true,
            '/' if signoj.peek() == Some(&'/') => {
                // comentario: saltar hasta el fin de la línea
                while let Some(&s) = signoj.peek() {
                    if s == '\n' {
                        break;
                    }
                    signoj.next();
                }
            }
            '{' => nombro += 1,
            '}' => nombro -= 1,
            _ => {}
        }
    }
    nombro
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn vinktoj_en_teksto_kaj_komentoj_ne_kalkuliĝas() {
        assert_eq!(malfermitaj_vinktoj("se vera {"), 1);
        assert_eq!(malfermitaj_vinktoj("se vera { presu 1; }"), 0);
        assert_eq!(malfermitaj_vinktoj(r#"presu "{";"#), 0);
        assert_eq!(malfermitaj_vinktoj(r#"presu "\"{";"#), 0);
        assert_eq!(malfermitaj_vinktoj("presu 1; // {"), 0);
    }

    /// Ejecuta varias líneas como en la consola y devuelve lo impreso.
    fn konzolo_kun(linioj: &[&str]) -> String {
        let mut i = Interpretilo::nova(Vec::new());
        for l in linioj {
            ruli_en_konzolo(&mut i, l);
        }
        String::from_utf8(i.eligo()).unwrap()
    }

    #[test]
    fn konzolo_memoras_variablojn() {
        assert_eq!(konzolo_kun(&["estu a = 20", "a = a + 22;", "presu a"]), "42\n");
    }

    #[test]
    fn konzolo_sen_punktokomo_kaj_kun_komento() {
        assert_eq!(konzolo_kun(&["presu 5 // komento"]), "5\n");
    }
}
