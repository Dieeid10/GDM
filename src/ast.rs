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
/// - Objekto = una clase, interfaz o `elekto` definida por el usuario, por su nombre
///   (`b: Besto`, `p: Parolanto`, `k: Koloro`). Una clase o interfaz también puede valer `nenio`.
///
/// Colecciones. El tipo de los elementos es OPCIONAL:
/// - `listo` acepta cualquier cosa; `listo<entjero>` solo enteros.
/// - `None` significa "sin restricción".
#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Entjero,
    Reelo,
    Teksto,
    Bulea,
    Objekto(String),
    /// `listo` / `listo<T>`: lista
    Listo(Option<Box<Tipo>>),
    /// `vortaro` / `vortaro<K, V>`: diccionario ("vortaro" = libro de palabras)
    Vortaro(Option<Box<(Tipo, Tipo)>>),
    /// `aro` / `aro<T>`: conjunto
    Aro(Option<Box<Tipo>>),
    /// `opo` / `opo<A, B, ...>`: tupla (de duopo, triopo...)
    Opo(Option<Vec<Tipo>>),
    /// `stako` / `stako<T>`: pila
    Stako(Option<Box<Tipo>>),
    /// `vico` / `vico<T>`: cola
    Vico(Option<Box<Tipo>>),
    /// `intervalo`: rango de enteros (0..10)
    Intervalo,
}

impl Tipo {
    /// Convierte un nombre simple (sin `<...>`) en tipo.
    ///
    /// Devuelve `None` si `nomo` no corresponde a un tipo del lenguaje.
    /// - "nenio" no es un tipo de dato y también devuelve `None`.
    pub fn el_nomo(nomo: &str) -> Option<Tipo> {
        match nomo {
            "entjero" => Some(Tipo::Entjero),
            "reelo" => Some(Tipo::Reelo),
            "teksto" => Some(Tipo::Teksto),
            "bulea" => Some(Tipo::Bulea),
            "listo" => Some(Tipo::Listo(None)),
            "vortaro" => Some(Tipo::Vortaro(None)),
            "aro" => Some(Tipo::Aro(None)),
            "opo" => Some(Tipo::Opo(None)),
            "stako" => Some(Tipo::Stako(None)),
            "vico" => Some(Tipo::Vico(None)),
            "intervalo" => Some(Tipo::Intervalo),
            _ => None,
        }
    }

    /// Como `el_nomo`, pero cualquier otro nombre se toma como clase, interfaz o elekto.
    /// Si existe o no, lo verifica el intérprete antes de ejecutar.
    pub fn el_nomo_aŭ_objekto(nomo: String) -> Tipo {
        Tipo::el_nomo(&nomo).unwrap_or(Tipo::Objekto(nomo))
    }

    /// Nombre del tipo tal como se escribe en gdm, con sus parámetros:
    /// "entjero", "listo<teksto>", "vortaro<teksto, entjero>"...
    /// "nomo" significa "nombre".
    pub fn nomo(&self) -> String {
        self.to_string()
    }
}

impl std::fmt::Display for Tipo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tipo::Entjero => write!(f, "entjero"),
            Tipo::Reelo => write!(f, "reelo"),
            Tipo::Teksto => write!(f, "teksto"),
            Tipo::Bulea => write!(f, "bulea"),
            Tipo::Objekto(nomo) => write!(f, "{nomo}"),
            Tipo::Listo(None) => write!(f, "listo"),
            Tipo::Listo(Some(t)) => write!(f, "listo<{t}>"),
            Tipo::Vortaro(None) => write!(f, "vortaro"),
            Tipo::Vortaro(Some(kv)) => write!(f, "vortaro<{}, {}>", kv.0, kv.1),
            Tipo::Aro(None) => write!(f, "aro"),
            Tipo::Aro(Some(t)) => write!(f, "aro<{t}>"),
            Tipo::Opo(None) => write!(f, "opo"),
            Tipo::Opo(Some(tt)) => {
                let partoj: Vec<String> = tt.iter().map(|t| t.to_string()).collect();
                write!(f, "opo<{}>", partoj.join(", "))
            }
            Tipo::Stako(None) => write!(f, "stako"),
            Tipo::Stako(Some(t)) => write!(f, "stako<{t}>"),
            Tipo::Vico(None) => write!(f, "vico"),
            Tipo::Vico(Some(t)) => write!(f, "vico<{t}>"),
            Tipo::Intervalo => write!(f, "intervalo"),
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

    En,       // en: ¿está adentro? (3 en [1, 2, 3] -> vera)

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
            Operatoro::En => "en",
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

    // --- Colecciones ---
    /// `[1, 2, 3]`
    Listo { elementoj: Vec<Esprimo>, linio: usize },
    /// `{"a": 1, "b": 2}`. "paroj" = "pares".
    Vortaro { paroj: Vec<(Esprimo, Esprimo)>, linio: usize },
    /// `(1, "du", vera)`; con un solo elemento, `(1,)`.
    Opo { elementoj: Vec<Esprimo>, linio: usize },
    /// `a..b` (sin b) o `a..=b` (con b, "inkluziva").
    Intervalo { komenco: Box<Esprimo>, fino: Box<Esprimo>, inkluziva: bool, linio: usize },
    /// `kolekto[indekso]`: un elemento, o una parte si el índice es un rango.
    Indeksado { objekto: Box<Esprimo>, indekso: Box<Esprimo>, linio: usize },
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

/// Una variante de un `elekto`: `Cirklo(reelo)` o `Ruĝa` (sin datos).
#[derive(Debug, Clone, PartialEq)]
pub struct Varianto {
    pub nomo: String,
    pub kampoj: Vec<Tipo>,
    pub linio: usize,
}

/// Definición de un enum: `elekto Formo { Cirklo(reelo), Kvadrato(reelo), Punkto }`.
/// "elekto" significa "elección": un valor es UNA de las variantes.
#[derive(Debug, Clone, PartialEq)]
pub struct ElektoDifino {
    pub nomo: String,
    pub variantoj: Vec<Varianto>,
    pub linio: usize,
}

/// Patrón de un caso de `kongruu`. "ŝablono" significa "molde, patrón".
#[derive(Debug, Clone, PartialEq)]
pub enum Ŝablono {
    /// `Formo.Cirklo(r)`: una variante; los nombres reciben los datos (`_` = ignorar).
    Varianto { elekto: String, varianto: String, ligoj: Vec<String>, linio: usize },
    /// `1`, `"saluton"`, `vera`, `nenio`: un valor fijo.
    Valoro(Esprimo),
    /// `alie`: cualquier otro caso. "ĉio" = "todo".
    Ĉio,
}

/// Un caso de `kongruu`: `ŝablono => { korpo }`. "kazo" significa "caso".
#[derive(Debug, Clone, PartialEq)]
pub struct Kazo {
    pub ŝablono: Ŝablono,
    pub korpo: Vec<Ordono>,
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
    /// Definición de enum.
    Elekto(ElektoDifino),
    /// `por x en kolekto { }` o `por i, x en kolekto { }`.
    Por { variabloj: Vec<String>, kolekto: Esprimo, korpo: Vec<Ordono>, linio: usize },
    /// `kolekto[indekso] = esprimo;`
    IndeksAsigno { objekto: Esprimo, indekso: Esprimo, esprimo: Esprimo, linio: usize },
    /// `haltu;`: sale del `dum` o `por` más cercano (break).
    Haltu { linio: usize },
    /// `daŭrigu;`: salta a la próxima vuelta del `dum` o `por` (continue).
    Daŭrigu { linio: usize },
    /// `kongruu esprimo { kazoj }` (match).
    Kongruu { esprimo: Esprimo, kazoj: Vec<Kazo>, linio: usize },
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
