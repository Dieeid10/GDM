// token.rs — Los "ladrillos" del lenguaje.
//
// El lexer lee texto crudo ("estu x = 5;") y lo corta en tokens:
//   [Estu] [Identigilo("x")] [Egala] [Entjero(5)] [Punktokomo]
// Después el parser trabaja con esta lista, no con el texto.

use std::fmt;

/// Tipo lógico asignado a cada token reconocido por el lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenTipo {
    // --- Símbolos de un caracter ---
    MaldekstraKrampo, // (
    DekstraKrampo,    // )
    MaldekstraVinkto, // {
    DekstraVinkto,    // }
    Komo,             // ,
    Punkto,           // .
    Punktokomo,       // ;
    Plus,             // +
    Minus,            // -
    Stelo,            // *
    Oblikvo,          // /
    Procento,         // %
    Dupunkto,         // :
    MaldekstraKvadrata, // [
    DekstraKvadrata,    // ]

    // --- Símbolos de uno o dos caracteres ---
    Egala,       // =
    EgalaEgala,  // ==
    NeEgala,     // !=
    Pli,         // >
    PliEgala,    // >=
    Malpli,      // <
    MalpliEgala, // <=
    Punktoj,      // ..    rango sin el final:  0..10  → 0, 1, ..., 9
    PunktojEgala, // ..=   rango con el final:  1..=10 → 1, 2, ..., 10
    Sago,         // =>    en los casos de `kongruu` ("sago" = flecha)

    // --- Literales ---
    Identigilo(String), // nombres: x, nomo, ĉiuj_pomoj
    Teksto(String),     // "saluton"
    Entjero(i64),       // 42
    Reelo(f64),         // 3.14, 2.71828

    // --- Palabras clave (en esperanto) ---
    Estu,    // declarar variable   (esti = ser -> "estu" = "que sea")
    Funkcio, // definir función
    Redonu,  // return              (redoni = devolver)
    Se,      // if
    Alie,    // else
    Dum,     // while
    Vera,    // true
    Malvera, // false               (mal- = lo opuesto: vera -> malvera)
    Nenio,   // null / nada
    Kaj,     // and
    Au,      // or  (aŭ / aux)
    Ne,      // not
    Presu,   // print               (presi = imprimir)

    // --- Clases e interfaces ---
    Klaso,      // class
    Interfaco,  // interface
    Etendas,    // extends             (etendi = extender)
    Realigas,   // implements          (realigi = realizar, implementar)
    Mem,        // this / self         (mem = uno mismo)
    Nova,       // new                 (nova = nuevo)
    Konstruilo, // constructor         (konstrui = construir; -ilo = herramienta)
    Patro,      // super               (patro = padre)

    // --- Colecciones, enums y match ---
    Por,     // for                 (por = para)
    En,      // in                  (en = en)
    Elekto,  // enum                (elekto = elección)
    Kongruu, // match               (kongrui = coincidir)
    Haltu,   // break               (halti = detenerse)
    Daŭrigu, // continue            (daŭrigi = continuar)

    Fino, // fin del archivo
}

/// Unidad léxica reconocida dentro del código fuente.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// Clasificación del token.
    pub tipo: TokenTipo,
    /// Fragmento original del texto que produjo el token (útil para mensajes de error).
    pub teksto: String,
    /// Línea de origen en la que apareció el token.
    pub linio: usize,
}

/// Convierte una palabra en palabra clave, si lo es.
///
/// La palabra ya llega normalizada por el lexer: el "sistema x" (aux, cxiuj...)
/// se convierte a letras esperanto (aŭ, ĉiuj...) antes de llamar a esta función,
/// así que acá alcanza con las formas con superíndices.
pub fn ŝlosilvorto(vorto: &str) -> Option<TokenTipo> {
    let tipo = match vorto {
        "estu" => TokenTipo::Estu,
        "funkcio" => TokenTipo::Funkcio,
        "redonu" => TokenTipo::Redonu,
        "se" => TokenTipo::Se,
        "alie" => TokenTipo::Alie,
        "dum" => TokenTipo::Dum,
        "vera" => TokenTipo::Vera,
        "malvera" => TokenTipo::Malvera,
        "nenio" => TokenTipo::Nenio,
        "kaj" => TokenTipo::Kaj,
        "aŭ" => TokenTipo::Au,
        "ne" => TokenTipo::Ne,
        "presu" => TokenTipo::Presu,
        "klaso" => TokenTipo::Klaso,
        "interfaco" => TokenTipo::Interfaco,
        "etendas" => TokenTipo::Etendas,
        "realigas" => TokenTipo::Realigas,
        "mem" => TokenTipo::Mem,
        "nova" => TokenTipo::Nova,
        "konstruilo" => TokenTipo::Konstruilo,
        "patro" => TokenTipo::Patro,
        "por" => TokenTipo::Por,
        "en" => TokenTipo::En,
        "elekto" => TokenTipo::Elekto,
        "kongruu" => TokenTipo::Kongruu,
        "haltu" => TokenTipo::Haltu,
        "daŭrigu" => TokenTipo::Daŭrigu,
        _ => return None,
    };
    Some(tipo)
}

impl fmt::Display for Token {
    /// Representa el token con su línea, tipo y texto original para facilitar diagnósticos.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[linio {}] {:?} '{}'", self.linio, self.tipo, self.teksto)
    }
}
