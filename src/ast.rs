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
/// - Objekto = una clase o interfaz definida por el usuario, por su nombre
///   (`b: Besto`, `p: Parolanto`). Una variable de este tipo también puede valer `nenio`.
#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Entjero,
    Reelo,
    Teksto,
    Bulea,
    Objekto(String),
}

impl Tipo {
    /// Convierte el nombre escrito en Esperanto a un tipo primitivo.
    ///
    /// Devuelve `None` si `nomo` no corresponde a un tipo primitivo.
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

    /// Como `el_nomo`, pero cualquier otro nombre se toma como clase o interfaz.
    /// Si esa clase existe o no, lo verifica el intérprete antes de ejecutar.
    pub fn el_nomo_aŭ_objekto(nomo: String) -> Tipo {
        Tipo::el_nomo(&nomo).unwrap_or(Tipo::Objekto(nomo))
    }

    /// Nombre del tipo tal como se escribe en gdm. Se usa en mensajes de error.
    /// "nomo" significa "nombre".
    pub fn nomo(&self) -> &str {
        match self {
            Tipo::Entjero => "entjero",
            Tipo::Reelo => "reelo",
            Tipo::Teksto => "teksto",
            Tipo::Bulea => "bulea",
            Tipo::Objekto(nomo) => nomo,
        }
    }
}

/// Operador que puede aparecer dentro de una expresión.
///
/// Los símbolos indican la operación escrita en el programa fuente.
/// Los nombres están en Esperanto:
/// Aldono (Suma), Subtraho (Resta), Multipliko (Multiplicación),
/// Divido (División), Modulo (Módulo), Egaleco (Igualdad),
/// NeEgaleco (Desigualdad), Kaj (Y), Au (O), Ne (Negación lógica)
/// y Negativo (cambio de signo).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operatoro {
    // --- Binarios ---
    Aldono,          // +: aldono / suma
    Subtraho,        // -: subtraho / resta (a - b)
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

    // --- Unarios ---
    Ne,       // !: ne / negación lógica (ne vera -> malvera)
    Negativo, // -: negativo / cambio de signo (-5). Distinto de Subtraho,
              //    que siempre tiene dos operandos.
}

impl Operatoro {
    /// Símbolo del operador, para mostrarlo en mensajes de error.
    /// "simbolo" significa "símbolo".
    pub fn simbolo(&self) -> &'static str {
        match self {
            Operatoro::Aldono => "+",
            Operatoro::Subtraho => "-",
            Operatoro::Multipliko => "*",
            Operatoro::Divido => "/",
            Operatoro::Modulo => "%",
            Operatoro::Egaleco => "==",
            Operatoro::NeEgaleco => "!=",
            Operatoro::MalpliOlEgaleco => "<=",
            Operatoro::MalpliOl => "<",
            Operatoro::PliOlEgaleco => ">=",
            Operatoro::PliOl => ">",
            Operatoro::Kaj => "kaj",
            Operatoro::Au => "aŭ",
            Operatoro::Ne => "ne",
            Operatoro::Negativo => "-",
        }
    }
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
    Binara { op: Operatoro, maldekstra: Box<Esprimo>, dekstra: Box<Esprimo>, linio: usize },

    // --- Objetos ---
    /// Lectura de un campo: `objekto.kampo`. "atingo" significa "acceso".
    Atingo { objekto: Box<Esprimo>, kampo: String, linio: usize },
    /// Llamada a un método: `objekto.metodo(argumentoj)`.
    MetodoAlvoko { objekto: Box<Esprimo>, metodo: String, argumentoj: Vec<Esprimo>, linio: usize },
    /// Creación de un objeto: `nova Klaso(argumentoj)`.
    Nova { klaso: String, argumentoj: Vec<Esprimo>, linio: usize },
    /// El objeto actual dentro de un método: `mem` (this / self).
    Mem { linio: usize },
    /// Llamada a la clase padre (super):
    /// - `patro.metodo(...)` → `metodo: Some("metodo")`
    /// - `patro(...)` dentro de un constructor → `metodo: None` (constructor del padre)
    PatraAlvoko { metodo: Option<String>, argumentoj: Vec<Esprimo>, linio: usize },
}

/// Parámetro de una función: nombre, tipo declarado y línea.
#[derive(Debug, Clone, PartialEq)]
pub struct Parametro {
    pub nomo: String,
    pub tipo: Tipo,
    pub linio: usize,
}

/// Una función con cuerpo: método de una clase o constructor.
/// "metodo" significa "método".
#[derive(Debug, Clone, PartialEq)]
pub struct Metodo {
    pub nomo: String,
    pub parametroj: Vec<Parametro>,
    pub korpo: Vec<Ordono>,
    pub redonas: Option<Tipo>,
    pub linio: usize,
}

/// Campo de una clase: `nomo: teksto;` o con valor inicial `aĝo: entjero = 0;`.
/// Sin valor inicial, empieza en 0, 0.0, "", malvera o nenio según el tipo.
/// "kampo" significa "campo"; "komenca" significa "inicial".
#[derive(Debug, Clone, PartialEq)]
pub struct Kampo {
    pub nomo: String,
    pub tipo: Tipo,
    pub komenca: Option<Esprimo>,
    pub linio: usize,
}

/// Definición de una clase.
///
/// `klaso Hundo etendas Besto realigas Parolanto, Ludanto { ... }`
/// - `patro`: la clase de la que hereda (`etendas`), si hay.
/// - `interfacoj`: las interfaces que promete cumplir (`realigas`).
#[derive(Debug, Clone, PartialEq)]
pub struct KlasoDifino {
    pub nomo: String,
    pub patro: Option<String>,
    pub interfacoj: Vec<String>,
    pub kampoj: Vec<Kampo>,
    pub konstruilo: Option<Metodo>,
    pub metodoj: Vec<Metodo>,
    pub linio: usize,
}

/// Firma de un método dentro de una interfaz: nombre, parámetros y retorno,
/// pero SIN cuerpo. "subskribo" significa "firma".
#[derive(Debug, Clone, PartialEq)]
pub struct Subskribo {
    pub nomo: String,
    pub parametroj: Vec<Parametro>,
    pub redonas: Option<Tipo>,
    pub linio: usize,
}

/// Definición de una interfaz: una lista de métodos que una clase debe tener.
#[derive(Debug, Clone, PartialEq)]
pub struct InterfacoDifino {
    pub nomo: String,
    pub metodoj: Vec<Subskribo>,
    pub linio: usize,
}

/// Instrucción que puede ejecutar el programa.
///
/// "Ordono" significa "mandato" u "orden que se da" (de ordoni = ordenar, mandar).
/// No confundir con "ordo", que es "orden" en el sentido de organización.
///
/// Todas las variantes guardan `linio` para poder informar errores
/// en tiempo de ejecución con la línea correcta.
#[derive(Debug, Clone, PartialEq)]
pub enum Ordono {
    /// Declaración: guarda el resultado de `esprimo` en una variable nueva.
    ///
    /// "Estu" puede interpretarse como "Sea" o "Establece".
    Estu { nomo: String, tipo: Option<Tipo>, esprimo: Esprimo, linio: usize },
    /// Condicional.
    ///
    /// `kondiĉo` significa "condición", `tiam` significa "entonces" y
    /// `alie` significa "en otro caso". `alie` es opcional.
    Se { kondiĉo: Esprimo, tiam: Vec<Ordono>, alie: Option<Vec<Ordono>>, linio: usize },
    /// Ciclo mientras se cumple una condición.
    ///
    /// `kondiĉo` es la condición y `korpo` ("cuerpo") contiene las órdenes
    /// que se repiten.
    Dum { kondiĉo: Esprimo, korpo: Vec<Ordono>, linio: usize },
    /// Asignación a una variable que ya existe ("asigno" = asignación).
    Asigno { nomo: String, esprimo: Esprimo, linio: usize },
    /// Imprime el valor de una expresión ("presu" = imprimí).
    Presu { esprimo: Esprimo, linio: usize },
    /// Expresión usada como instrucción, por ejemplo una llamada: `saluti();`.
    EsprimoOrdono { esprimo: Esprimo, linio: usize },
    /// Devuelve un valor desde una función ("redonu" = devolvé).
    Redonu { esprimo: Option<Esprimo>, linio: usize },
    /// Definición de función. `redonas` ("devuelve") es el tipo de retorno, si lo hay.
    Funkcio { nomo: String, parametroj: Vec<Parametro>, korpo: Vec<Ordono>, redonas: Option<Tipo>, linio: usize },
    /// Asignación a un campo: `objekto.kampo = esprimo;`.
    KampoAsigno { objekto: Esprimo, kampo: String, esprimo: Esprimo, linio: usize },
    /// Definición de clase.
    Klaso(KlasoDifino),
    /// Definición de interfaz.
    Interfaco(InterfacoDifino),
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
