// main.rs — Punto de entrada de gdm.
//
//   cargo run                     -> abre la consola interactiva (REPL)
//   cargo run -- ekzemploj/saluton.gdm   -> lee un archivo
//
// Por ahora solo mostramos los tokens. Cuando tengamos parser e
// intérprete, acá es donde se va a ejecutar el programa.
#![allow(dead_code, unused_imports)]

mod lexer;
mod token;
mod ast;
mod parser;

use lexer::Leksilo;
use std::io::{self, Write};
use std::{env, fs, process};

/// Punto de entrada del programa.
///
/// Sin argumentos abre la consola interactiva; con un argumento intenta ejecutar ese archivo.
/// Más de un argumento produce un mensaje de uso y termina con el código 64.
fn main() {
    let argumentoj: Vec<String> = env::args().collect();
    match argumentoj.len() {
        1 => konzolo(),
        2 => ruli_dosieron(&argumentoj[1]),
        _ => {
            eprintln!("Uzo: gdm [dosiero.gdm]");
            process::exit(64);
        }
    }
}

/// Lee un archivo fuente y solicita su ejecución.
///
/// Si el archivo no puede abrirse termina con el código 66; si contiene errores léxicos
/// termina con el código 65. Una ejecución correcta termina normalmente.
fn ruli_dosieron(vojo: &str) {
    let fonto = fs::read_to_string(vojo).unwrap_or_else(|e| {
        eprintln!("Ne eblis legi '{vojo}': {e}");
        process::exit(66);
    });
    if !ruli(&fonto) {
        process::exit(65);
    }
}

/// Ejecuta el modo interactivo del lenguaje.
///
/// Muestra un indicador, lee una línea por cada iteración y la procesa como código fuente.
/// Termina al recibir fin de entrada, normalmente con Ctrl+D.
fn konzolo() {
    println!("gdm 0.1 — por homoj, de homoj. (Ctrl+D por eliri)");
    let mut linio = String::new();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        linio.clear();
        if io::stdin().read_line(&mut linio).unwrap_or(0) == 0 {
            println!("\nĜis revido!");
            break;
        }
        ruli(&linio);
    }
}

/// Ejecuta el proceso léxico de una fuente y muestra sus tokens o errores.
///
/// Devuelve `true` cuando el texto se analiza sin errores y `false` si contiene errores léxicos.
fn ruli(fonto: &str) -> bool {
    match Leksilo::nova(fonto).skani() {
        Ok(tokenoj) => {
            for t in tokenoj {
                println!("{t}");
            }
            true
        }
        Err(eraroj) => {
            for e in eraroj {
                eprintln!("{e}");
            }
            false
        }
    }
}
