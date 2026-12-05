// AST (Arbo de Sintaksa Analizo) / AST (Árbol de Sintaxis Abstracta):
// tipos utilizados por el compilador para representar el significado
// estructurado del código escrito en Esperanto GDM.

/// Tipo de dato admitido por el lenguaje.
///
/// En Esperanto:
/// - Entjero = Entero
/// - Reelo = Real (número decimal)
/// - Teksto = Texto
/// - Bulea = Booleano
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tipo {
    Entjero,
    Reelo,
    Teksto,
    Bulea,
}

impl Tipo {
    /// Convierte el nombre escrito en Esperanto a su variante correspondiente.
    ///
    /// Devuelve `None` si `nomo` no corresponde a un tipo conocido.
    /// - "nenio" no es un tipo de dato y también devuelve `None`.
    pub fn el_nomo(nomo: &str) -> Option<Tipo> {
        match nomo {
            "entjero" => Some(Tipo::Entjero),
            "reelo" => Some(Tipo::Reelo),
            "teksto" => Some(Tipo::Teksto),
            "bulea" => Some(Tipo::Bulea),
            _ => None,
        }
    }
}

/// Operador que puede aparecer dentro de una expresión.
///
/// Los símbolos indican la operación escrita en el programa fuente.
/// Los nombres están en Esperanto:
/// Aldono (Suma), Subtraho (Resta), Multipliko (Multiplicación),
/// Divido (División), Modulo (Módulo), Egaleco (Igualdad),
/// NeEgaleco (Desigualdad), Kaj (Y), Au (O) y Ne (Negación).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operatoro {
    Aldono,          // +: aldono / suma
    Subtraho,        // -: subtraho / resta
    Multipliko,      // *: multipliko / multiplicación
    Divido,          // /: divido / división
    Modulo,          // %: modulo / módulo o resto
    Egaleco,         // ==: egaleco / igualdad
    NeEgaleco,       // !=: ne egaleco / desigualdad
    MalpliOlEgaleco, // <=: malpli ol egaleco / menor o igual que
    MalpliOl,        // <: malpli ol / menor que
    PliOlEgaleco,    // >=: pli ol egaleco / mayor o igual que
    PliOl,           // >: pli ol / mayor que
    Kaj,             // &&: kaj / y lógico
    Au,              // ||: aŭ / o lógico
    Ne,              // !: ne / negación lógica
}

/// Valor o operación que puede evaluarse dentro de una expresión.
///
/// Un nodo `Esprimo` representa una unidad de cálculo: un literal,
/// una variable, una llamada a función o una operación unaria/binaria.
#[derive(Debug, Clone, PartialEq)]
pub enum Esprimo {
    /// Literal entero. `i64` permite almacenar números enteros con signo.
    Entjero(i64),
    /// Literal real. `f64` permite almacenar números decimales.
    Reelo(f64),
    /// Literal de texto. `String` contiene el contenido de la cadena.
    Teksto(String),
    /// Literal booleano: verdadero o falso.
    Bulea(bool),
    /// Valor nulo o vacío. En Esperanto se representa con `Nenio`.
    Nenio,
    /// Referencia a una variable.
    ///
    /// `nomo` es el nombre de la variable y `linio` registra su línea fuente.
    Variablo { nomo: String, linio: usize },
    /// Llamada a una función.
    ///
    /// `nomo` es el nombre de la función, `argumentoj` contiene los valores
    /// pasados en la llamada y `linio` registra la posición en el código.
    Alvoko { nomo: String, argumentoj: Vec<Esprimo>, linio: usize },
    /// Operación con un solo operando.
    ///
    /// `op` indica la operación, `dekstra` contiene el operando y `linio`
    /// registra la línea donde aparece. "Dekstra" significa "derecha".
    Unara { op: Operatoro, dekstra: Box<Esprimo>, linio: usize },
    /// Operación con dos operandos.
    ///
    /// `maldekstra` significa "izquierda", `dekstra` significa "derecha".
    /// Ambos se almacenan como `Box<Esprimo>` para representar el AST recursivamente.
    Binara { op: Operatoro, maldekstra: Box<Esprimo>, dekstra: Box<Esprimo>, linio: usize }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parametro {
    pub nomo: String,
    pub tipo: Tipo,
    pub linio: usize,
}

/// Orden o instrucción que puede ejecutar el programa.
///
/// Las variantes forman la parte ejecutable del AST:
/// asignación, condición y ciclo.
#[derive(Debug, Clone, PartialEq)]
pub enum Ordo {
    /// Declaración: guarda el resultado de `esprimo` en una variable.
    ///
    /// "Estu" puede interpretarse como "Sea" o "Establece".
    Estu { nomo: String, tipo: Option<Tipo>, esprimo: Esprimo, linio: usize },
    /// Condicional.
    ///
    /// `kondiĉo` significa "condición", `tiam` significa "entonces" y
    /// `alie` significa "en otro caso". `alie` es opcional.
    Se { kondiĉo: Esprimo, tiam: Vec<Ordo>, alie: Option<Vec<Ordo>>, linio: usize },
    /// Ciclo mientras se cumple una condición.
    ///
    /// `kondiĉo` es la condición y `korpo` ("cuerpo") contiene las órdenes
    /// que se repiten.
    Dum { kondiĉo: Esprimo, korpo: Vec<Ordo>, linio: usize },
    Asigno { nomo: String, esprimo: Esprimo, linio: usize },
    Presu(Esprimo),
    EsprimoOrdo(Esprimo),
    Redonu { esprimo: Option<Esprimo>, linio: usize },
    Funkcio { nomo: String, parametroj: Vec<Parametro>, korpo: Vec<Ordo>, redonas: Option<Tipo>, linio: usize },
}



#[cfg(test)]
mod testoj {
    use super::*;

    // Prueba que los nombres esperanto de los tipos se conviertan correctamente.
    #[test]
    fn el_nomo() {
        assert_eq!(Tipo::el_nomo("entjero"), Some(Tipo::Entjero));
        assert_eq!(Tipo::el_nomo("reelo"), Some(Tipo::Reelo));
        assert_eq!(Tipo::el_nomo("teksto"), Some(Tipo::Teksto));
        assert_eq!(Tipo::el_nomo("bulea"), Some(Tipo::Bulea));
        assert_eq!(Tipo::el_nomo("nenio"), None);
    }
}