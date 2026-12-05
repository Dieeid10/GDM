// token.rs — Los "ladrillos" del lenguaje.
//
// El lexer lee texto crudo ("estu x = 5;") y lo corta en tokens:
//   [Estu] [Identigilo("x")] [Egala] [Nombro(5.0)] [Punktokomo]
// Despues el parser trabaja con esta lista, no con el texto.

use std::fmt;

/// Tipo lógico asignado a cada token reconocido por el lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenTipo {
    // --- Simbolos de un caracter ---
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

    // --- Simbolos de uno o dos caracteres ---
    Egala,        // =
    EgalaEgala,   // ==
    NeEgala,      // !=
    Pli,          // >
    PliEgala,     // >=
    Malpli,       // <
    MalpliEgala,  // <=

    // --- Literales ---
    Identigilo(String), // nombres: x, nomo, ĉiuj_pomoj
    Teksto(String),     // "saluton"
    Entjero(i64),        // 42,
    Reelo(f64),          // 3.14, 2.71828

    // --- Palabras clave (en esperanto) ---
    Estu,     // declarar variable   (esti = ser -> "estu" = "que sea")
    Funkcio,  // definir funcion
    Redonu,   // return              (redoni = devolver)
    Se,       // if
    Alie,     // else
    Dum,      // while
    Vera,     // true
    Malvera,  // false               (mal- = lo opuesto: vera -> malvera)
    Nenio,    // null / nada
    Kaj,      // and
    Au,       // or  (aŭ / aux)
    Ne,       // not
    Presu,    // print               (presi = imprimir)

    Fino, // fin del archivo
}

/// Unidad léxica reconocida dentro del código fuente.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// Clasificación del token.
    pub tipo: TokenTipo,
    /// Fragmento original del texto que produjo el token.
    pub teksto: String, // el texto original, util para mensajes de error
    /// Línea de origen en la que apareció el token.
    pub linio: usize,   // en que linea aparece
}

/// Convierte una palabra en palabra clave, si lo es.
///
/// Aceptamos el "sistema x": quien no tenga teclado esperanto
/// puede escribir "aux" en vez de "aŭ" (cx = ĉ, gx = ĝ, sx = ŝ, ux = ŭ...).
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
        "kaj"  => TokenTipo::Kaj,
        "aŭ" | "aux" => TokenTipo::Au,
        "ne" => TokenTipo::Ne,
        "presu" => TokenTipo::Presu,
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
