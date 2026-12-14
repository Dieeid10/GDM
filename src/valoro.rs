// valoro.rs — Los valores que existen mientras el programa se ejecuta.
//
// El AST describe el código ("sumar 1 y 2"); un `Valoro` es el resultado
// concreto de ejecutarlo ("3").
//
// Valores "por referencia": objetos, listas, diccionarios, conjuntos, pilas y colas
// se guardan como `Rc<RefCell<...>>`.
//   - `Rc` (contador de referencias) permite que varias variables apunten
//     al MISMO valor. Copiar la variable copia la flecha, no el contenido.
//   - `RefCell` permite modificar el contenido aunque esté compartido.
// Por eso, después de `estu b = a; b.aldoni(1);`, también `a` tiene el 1.
//
// Valores "por copia" (no se pueden modificar): números, textos, booleanos,
// tuplas (`opo`), rangos (`intervalo`) y variantes de `elekto`.
//
// "valoro" significa "valor".

use crate::ast::{Kampo, Metodo, Tipo};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Valoro {
    Entjero(i64),
    Reelo(f64),
    Teksto(String),
    Bulea(bool),
    Nenio,
    Objekto(Rc<RefCell<Objekto>>),
    /// Lista. Las tres secuencias usan la misma estructura por dentro;
    /// lo que cambia son los métodos que ofrecen.
    Listo(Rc<RefCell<Sekvenco>>),
    /// Pila: se saca el último que entró.
    Stako(Rc<RefCell<Sekvenco>>),
    /// Cola: se saca el primero que entró.
    Vico(Rc<RefCell<Sekvenco>>),
    Vortaro(Rc<RefCell<VortaroDatumoj>>),
    Aro(Rc<RefCell<AroDatumoj>>),
    /// Tupla: no se puede modificar.
    Opo(Rc<Vec<Valoro>>),
    /// Rango `komenco..fino` (sin incluir `fino`).
    Intervalo(i64, i64),
    /// Una variante de un `elekto`: `Formo.Cirklo(2.0)`.
    Elekto(Rc<ElektoValoro>),
}

// ---------- Colecciones ----------

/// Elementos de una lista, pila o cola, y el tipo que deben tener (si se declaró).
/// "sekvenco" significa "secuencia"; "eroj" significa "elementos".
#[derive(Debug)]
pub struct Sekvenco {
    pub eroj: VecDeque<Valoro>,
    pub tipo: Option<Tipo>,
}

impl Sekvenco {
    pub fn nova(eroj: impl IntoIterator<Item = Valoro>) -> Rc<RefCell<Sekvenco>> {
        Rc::new(RefCell::new(Sekvenco { eroj: eroj.into_iter().collect(), tipo: None }))
    }
}

/// Clave de un diccionario o elemento de un conjunto.
///
/// Solo valores que no cambian y que se pueden comparar exactamente:
/// enteros, textos, booleanos, tuplas de esas cosas y variantes de elekto.
/// Un `reelo` no puede ser clave: 0.1 + 0.2 no es exactamente 0.3, y
/// buscar por él daría resultados sorpresivos.
/// "ŝlosilo" significa "llave".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ŝlosilo {
    Entjero(i64),
    Teksto(String),
    Bulea(bool),
    Opo(Vec<Ŝlosilo>),
    Elekto { elekto: String, varianto: String, datumoj: Vec<Ŝlosilo> },
}

impl Ŝlosilo {
    /// Vuelve a convertir la clave en un valor común.
    pub fn al_valoro(&self) -> Valoro {
        match self {
            Ŝlosilo::Entjero(n) => Valoro::Entjero(*n),
            Ŝlosilo::Teksto(t) => Valoro::Teksto(t.clone()),
            Ŝlosilo::Bulea(b) => Valoro::Bulea(*b),
            Ŝlosilo::Opo(eroj) => Valoro::Opo(Rc::new(eroj.iter().map(|e| e.al_valoro()).collect())),
            Ŝlosilo::Elekto { elekto, varianto, datumoj } => Valoro::Elekto(Rc::new(ElektoValoro {
                elekto: elekto.clone(),
                varianto: varianto.clone(),
                datumoj: datumoj.iter().map(|d| d.al_valoro()).collect(),
            })),
        }
    }
}

/// Diccionario que recuerda el orden en que se agregaron las claves
/// (así `por` lo recorre siempre igual, como en Python).
#[derive(Debug)]
pub struct VortaroDatumoj {
    /// Claves en orden de inserción.
    pub ŝlosiloj: Vec<Ŝlosilo>,
    pub valoroj: HashMap<Ŝlosilo, Valoro>,
    /// Tipos declarados de claves y valores, si los hay.
    pub tipo: Option<(Tipo, Tipo)>,
}

impl VortaroDatumoj {
    pub fn nova() -> Rc<RefCell<VortaroDatumoj>> {
        Rc::new(RefCell::new(VortaroDatumoj { ŝlosiloj: Vec::new(), valoroj: HashMap::new(), tipo: None }))
    }

    /// Agrega o reemplaza. Una clave nueva va al final; una existente queda en su lugar.
    pub fn meti(&mut self, ŝlosilo: Ŝlosilo, valoro: Valoro) {
        if !self.valoroj.contains_key(&ŝlosilo) {
            self.ŝlosiloj.push(ŝlosilo.clone());
        }
        self.valoroj.insert(ŝlosilo, valoro);
    }

    pub fn forigi(&mut self, ŝlosilo: &Ŝlosilo) -> Option<Valoro> {
        let valoro = self.valoroj.remove(ŝlosilo)?;
        self.ŝlosiloj.retain(|k| k != ŝlosilo);
        Some(valoro)
    }
}

/// Conjunto que recuerda el orden de inserción.
#[derive(Debug)]
pub struct AroDatumoj {
    pub eroj: Vec<Ŝlosilo>,
    pub ĉeestas: HashSet<Ŝlosilo>, // "ĉeestas" = "está presente"
    pub tipo: Option<Tipo>,
}

impl AroDatumoj {
    pub fn nova() -> Rc<RefCell<AroDatumoj>> {
        Rc::new(RefCell::new(AroDatumoj { eroj: Vec::new(), ĉeestas: HashSet::new(), tipo: None }))
    }

    /// Agrega si no estaba. Devuelve si lo agregó.
    pub fn aldoni(&mut self, ero: Ŝlosilo) -> bool {
        if self.ĉeestas.insert(ero.clone()) {
            self.eroj.push(ero);
            true
        } else {
            false
        }
    }

    pub fn forigi(&mut self, ero: &Ŝlosilo) -> bool {
        if self.ĉeestas.remove(ero) {
            self.eroj.retain(|e| e != ero);
            true
        } else {
            false
        }
    }
}

/// Valor de un enum: de qué `elekto` es, qué variante, y sus datos.
#[derive(Debug, PartialEq)]
pub struct ElektoValoro {
    pub elekto: String,
    pub varianto: String,
    pub datumoj: Vec<Valoro>,
}

// ---------- Clases y objetos ----------

/// Una clase ya registrada, lista para crear objetos.
#[derive(Debug)]
pub struct Klaso {
    pub nomo: String,
    /// La clase padre (`etendas`), ya resuelta.
    pub patro: Option<Rc<Klaso>>,
    /// Nombres de las interfaces que realiza (`realigas`).
    pub interfacoj: Vec<String>,
    /// Campos propios (los del padre están en `patro`).
    pub kampoj: Vec<Kampo>,
    pub konstruilo: Option<Rc<Metodo>>,
    pub metodoj: HashMap<String, Rc<Metodo>>,
}

impl Klaso {
    /// Busca un método en esta clase y, si no está, en sus padres.
    /// Devuelve el método y la clase donde se encontró: esa clase se necesita
    /// para saber a quién se refiere `patro` dentro del método.
    /// "trovi" significa "encontrar".
    pub fn trovi_metodon(self: &Rc<Self>, nomo: &str) -> Option<(Rc<Metodo>, Rc<Klaso>)> {
        let mut klaso = Some(self.clone());
        while let Some(k) = klaso {
            if let Some(m) = k.metodoj.get(nomo) {
                return Some((m.clone(), k));
            }
            klaso = k.patro.clone();
        }
        None
    }

    /// Busca el constructor más cercano: el propio o el de un padre.
    pub fn trovi_konstruilon(self: &Rc<Self>) -> Option<(Rc<Metodo>, Rc<Klaso>)> {
        let mut klaso = Some(self.clone());
        while let Some(k) = klaso {
            if let Some(m) = &k.konstruilo {
                return Some((m.clone(), k));
            }
            klaso = k.patro.clone();
        }
        None
    }

    /// Busca la declaración de un campo en esta clase o en sus padres.
    pub fn trovi_kampon(&self, nomo: &str) -> Option<&Kampo> {
        self.kampoj
            .iter()
            .find(|k| k.nomo == nomo)
            .or_else(|| self.patro.as_ref()?.trovi_kampon(nomo))
    }

    /// Todos los campos, empezando por los del padre más lejano.
    /// Es el orden en que se inicializan y en que se muestran.
    pub fn ĉiuj_kampoj(&self) -> Vec<&Kampo> {
        let mut kampoj = match &self.patro {
            Some(p) => p.ĉiuj_kampoj(),
            None => Vec::new(),
        };
        kampoj.extend(self.kampoj.iter());
        kampoj
    }

    /// ¿Un objeto de esta clase sirve donde se pide el tipo `tipo_nomo`?
    /// Sí, si es esta clase, alguno de sus padres, o una interfaz que
    /// esta clase o sus padres realizan.
    /// "estas" significa "es".
    pub fn estas(&self, tipo_nomo: &str) -> bool {
        self.nomo == tipo_nomo
            || self.interfacoj.iter().any(|i| i == tipo_nomo)
            || self.patro.as_ref().is_some_and(|p| p.estas(tipo_nomo))
    }
}

/// Un objeto: a qué clase pertenece y los valores de sus campos.
pub struct Objekto {
    pub klaso: Rc<Klaso>,
    pub kampoj: HashMap<String, Valoro>,
}

impl fmt::Debug for Objekto {
    // Solo el nombre de la clase: un objeto puede apuntar a sí mismo
    // (a.mi = a) y mostrarlo entero no terminaría nunca.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Objekto({})", self.klaso.nomo)
    }
}

// ---------- Igualdad ----------

impl PartialEq for Valoro {
    /// Igualdad de valores.
    /// - Colecciones: se comparan por CONTENIDO (`[1, 2] == [1, 2]` es vera).
    /// - Objetos de clases: solo son iguales si son EL MISMO objeto.
    fn eq(&self, alia: &Self) -> bool {
        use Valoro::*;
        match (self, alia) {
            (Entjero(a), Entjero(b)) => a == b,
            (Reelo(a), Reelo(b)) => a == b,
            (Teksto(a), Teksto(b)) => a == b,
            (Bulea(a), Bulea(b)) => a == b,
            (Nenio, Nenio) => true,
            (Objekto(a), Objekto(b)) => Rc::ptr_eq(a, b),
            (Listo(a), Listo(b)) | (Stako(a), Stako(b)) | (Vico(a), Vico(b)) => {
                Rc::ptr_eq(a, b) || a.borrow().eroj == b.borrow().eroj
            }
            (Vortaro(a), Vortaro(b)) => Rc::ptr_eq(a, b) || a.borrow().valoroj == b.borrow().valoroj,
            (Aro(a), Aro(b)) => Rc::ptr_eq(a, b) || a.borrow().ĉeestas == b.borrow().ĉeestas,
            (Opo(a), Opo(b)) => a == b,
            (Intervalo(a1, a2), Intervalo(b1, b2)) => a1 == b1 && a2 == b2,
            (Elekto(a), Elekto(b)) => a == b,
            _ => false,
        }
    }
}

impl Valoro {
    /// Nombre del tipo del valor, para mensajes de error y para `tipo(x)`.
    /// Para un objeto es el nombre de su clase; para un enum, el del elekto.
    pub fn tipo_nomo(&self) -> String {
        let kun_tipo = |bazo: &str, t: &Option<Tipo>| match t {
            Some(t) => format!("{bazo}<{t}>"),
            None => bazo.to_string(),
        };
        match self {
            Valoro::Entjero(_) => "entjero".into(),
            Valoro::Reelo(_) => "reelo".into(),
            Valoro::Teksto(_) => "teksto".into(),
            Valoro::Bulea(_) => "bulea".into(),
            Valoro::Nenio => "nenio".into(),
            Valoro::Objekto(o) => o.borrow().klaso.nomo.clone(),
            Valoro::Listo(l) => kun_tipo("listo", &l.borrow().tipo),
            Valoro::Stako(s) => kun_tipo("stako", &s.borrow().tipo),
            Valoro::Vico(v) => kun_tipo("vico", &v.borrow().tipo),
            Valoro::Aro(a) => kun_tipo("aro", &a.borrow().tipo),
            Valoro::Vortaro(v) => match &v.borrow().tipo {
                Some((k, val)) => format!("vortaro<{k}, {val}>"),
                None => "vortaro".into(),
            },
            Valoro::Opo(_) => "opo".into(),
            Valoro::Intervalo(..) => "intervalo".into(),
            Valoro::Elekto(e) => e.elekto.clone(),
        }
    }

    /// Si el valor es un número (entero o real), lo devuelve como `f64`.
    /// "nombro" significa "número".
    pub fn kiel_nombro(&self) -> Option<f64> {
        match self {
            Valoro::Entjero(n) => Some(*n as f64),
            Valoro::Reelo(r) => Some(*r),
            _ => None,
        }
    }

    /// Convierte el valor en clave de diccionario / elemento de conjunto, si se puede.
    pub fn kiel_ŝlosilo(&self) -> Option<Ŝlosilo> {
        match self {
            Valoro::Entjero(n) => Some(Ŝlosilo::Entjero(*n)),
            Valoro::Teksto(t) => Some(Ŝlosilo::Teksto(t.clone())),
            Valoro::Bulea(b) => Some(Ŝlosilo::Bulea(*b)),
            Valoro::Opo(eroj) => Some(Ŝlosilo::Opo(eroj.iter().map(|e| e.kiel_ŝlosilo()).collect::<Option<_>>()?)),
            Valoro::Elekto(e) => Some(Ŝlosilo::Elekto {
                elekto: e.elekto.clone(),
                varianto: e.varianto.clone(),
                datumoj: e.datumoj.iter().map(|d| d.kiel_ŝlosilo()).collect::<Option<_>>()?,
            }),
            _ => None,
        }
    }

    /// Adapta el valor a un tipo declarado, si se puede.
    ///
    /// - Si ya es de ese tipo, queda igual.
    /// - Un `entjero` se acepta donde se espera `reelo` (5 → 5.0).
    /// - Donde se espera una clase o interfaz se acepta `nenio`, o un objeto
    ///   de esa clase, de una clase hija, o que realice esa interfaz.
    /// - Donde se espera un `elekto`, una variante de ese elekto.
    /// - Colecciones con tipo de elemento (`listo<entjero>`): se revisa cada
    ///   elemento y, si todos sirven, la colección QUEDA marcada con ese tipo.
    ///   Desde ahí, todo lo que se agregue se controla.
    /// - Cualquier otra combinación devuelve `None` (error de tipo).
    ///
    /// "konverti al" = "convertir a".
    pub fn konverti_al(self, tipo: &Tipo) -> Option<Valoro> {
        match (tipo, self) {
            (Tipo::Entjero, v @ Valoro::Entjero(_)) => Some(v),
            (Tipo::Reelo, v @ Valoro::Reelo(_)) => Some(v),
            (Tipo::Reelo, Valoro::Entjero(n)) => Some(Valoro::Reelo(n as f64)),
            (Tipo::Teksto, v @ Valoro::Teksto(_)) => Some(v),
            (Tipo::Bulea, v @ Valoro::Bulea(_)) => Some(v),
            (Tipo::Intervalo, v @ Valoro::Intervalo(..)) => Some(v),

            (Tipo::Objekto(_), Valoro::Nenio) => Some(Valoro::Nenio),
            (Tipo::Objekto(nomo), Valoro::Objekto(o)) if o.borrow().klaso.estas(nomo) => Some(Valoro::Objekto(o)),
            (Tipo::Objekto(nomo), Valoro::Elekto(e)) if &e.elekto == nomo => Some(Valoro::Elekto(e)),

            (Tipo::Listo(t), Valoro::Listo(l)) if marki_sekvencon(&l, t) => Some(Valoro::Listo(l)),
            (Tipo::Stako(t), Valoro::Stako(s)) if marki_sekvencon(&s, t) => Some(Valoro::Stako(s)),
            (Tipo::Vico(t), Valoro::Vico(v)) if marki_sekvencon(&v, t) => Some(Valoro::Vico(v)),
            (Tipo::Aro(t), Valoro::Aro(a)) if marki_aron(&a, t) => Some(Valoro::Aro(a)),
            (Tipo::Vortaro(t), Valoro::Vortaro(v)) if marki_vortaron(&v, t) => Some(Valoro::Vortaro(v)),

            (Tipo::Opo(None), v @ Valoro::Opo(_)) => Some(v),
            (Tipo::Opo(Some(tipoj)), Valoro::Opo(eroj)) if tipoj.len() == eroj.len() => {
                let novaj: Option<Vec<Valoro>> =
                    eroj.iter().zip(tipoj).map(|(e, t)| e.clone().konverti_al(t)).collect();
                Some(Valoro::Opo(Rc::new(novaj?)))
            }
            _ => None,
        }
    }

    /// Valor inicial de un campo sin `= valor`. "defaŭlta" = "por defecto".
    pub fn defaŭlta(tipo: &Tipo) -> Valoro {
        // Una colección vacía, ya marcada con su tipo de elemento.
        fn sekvenco(t: &Option<Box<Tipo>>) -> Rc<RefCell<Sekvenco>> {
            let s = Sekvenco::nova([]);
            s.borrow_mut().tipo = t.as_deref().cloned();
            s
        }
        match tipo {
            Tipo::Entjero => Valoro::Entjero(0),
            Tipo::Reelo => Valoro::Reelo(0.0),
            Tipo::Teksto => Valoro::Teksto(String::new()),
            Tipo::Bulea => Valoro::Bulea(false),
            Tipo::Objekto(_) => Valoro::Nenio,
            Tipo::Listo(t) => Valoro::Listo(sekvenco(t)),
            Tipo::Stako(t) => Valoro::Stako(sekvenco(t)),
            Tipo::Vico(t) => Valoro::Vico(sekvenco(t)),
            Tipo::Aro(t) => {
                let a = AroDatumoj::nova();
                a.borrow_mut().tipo = t.as_deref().cloned();
                Valoro::Aro(a)
            }
            Tipo::Vortaro(t) => {
                let v = VortaroDatumoj::nova();
                v.borrow_mut().tipo = t.as_deref().cloned();
                Valoro::Vortaro(v)
            }
            Tipo::Opo(None) => Valoro::Opo(Rc::new(Vec::new())),
            Tipo::Opo(Some(tt)) => Valoro::Opo(Rc::new(tt.iter().map(Valoro::defaŭlta).collect())),
            Tipo::Intervalo => Valoro::Intervalo(0, 0),
        }
    }

    /// Cómo se ve el valor DENTRO de una colección: los textos van entre
    /// comillas, para que `["1", 1]` no se vea como `[1, 1]`.
    /// `profundo` corta la recursión si una lista se contiene a sí misma.
    fn montri_interne(&self, profundo: usize) -> String {
        match self {
            Valoro::Teksto(t) => format!("{t:?}"),
            alia => alia.montri(profundo),
        }
    }

    /// Texto que muestra `presu`, con límite de profundidad.
    fn montri(&self, profundo: usize) -> String {
        if profundo > 20 {
            return "...".into();
        }
        let listigi = |eroj: &mut dyn Iterator<Item = &Valoro>| -> String {
            eroj.map(|e| e.montri_interne(profundo + 1)).collect::<Vec<_>>().join(", ")
        };
        match self {
            Valoro::Entjero(n) => n.to_string(),
            // `{:?}` en f64 siempre muestra la parte decimal: 3.0, no 3.
            // Así se distingue a simple vista un reelo de un entjero.
            Valoro::Reelo(r) => format!("{r:?}"),
            Valoro::Teksto(s) => s.clone(),
            Valoro::Bulea(true) => "vera".into(),
            Valoro::Bulea(false) => "malvera".into(),
            Valoro::Nenio => "nenio".into(),
            Valoro::Listo(l) => format!("[{}]", listigi(&mut l.borrow().eroj.iter())),
            Valoro::Stako(s) => format!("stako[{}]", listigi(&mut s.borrow().eroj.iter())),
            Valoro::Vico(v) => format!("vico[{}]", listigi(&mut v.borrow().eroj.iter())),
            Valoro::Aro(a) => {
                let eroj: Vec<Valoro> = a.borrow().eroj.iter().map(|e| e.al_valoro()).collect();
                format!("aro{{{}}}", listigi(&mut eroj.iter()))
            }
            Valoro::Vortaro(v) => {
                let v = v.borrow();
                let partoj: Vec<String> = v
                    .ŝlosiloj
                    .iter()
                    .map(|k| {
                        format!(
                            "{}: {}",
                            k.al_valoro().montri_interne(profundo + 1),
                            v.valoroj[k].montri_interne(profundo + 1)
                        )
                    })
                    .collect();
                format!("{{{}}}", partoj.join(", "))
            }
            // (1,) con un solo elemento, para que no parezca un número entre paréntesis.
            Valoro::Opo(eroj) if eroj.len() == 1 => format!("({},)", eroj[0].montri_interne(profundo + 1)),
            Valoro::Opo(eroj) => format!("({})", listigi(&mut eroj.iter())),
            Valoro::Intervalo(a, b) => format!("{a}..{b}"),
            Valoro::Elekto(e) if e.datumoj.is_empty() => format!("{}.{}", e.elekto, e.varianto),
            Valoro::Elekto(e) => format!("{}.{}({})", e.elekto, e.varianto, listigi(&mut e.datumoj.iter())),
            // Hundo { nomo: "Rex", aĝo: 3, posedanto: <Homo> }
            // Los objetos de adentro se muestran solo por su clase, para que
            // un objeto que se apunta a sí mismo no se imprima para siempre.
            Valoro::Objekto(o) => {
                let o = o.borrow();
                let partoj: Vec<String> = o
                    .klaso
                    .ĉiuj_kampoj()
                    .iter()
                    .map(|k| {
                        let v = match o.kampoj.get(&k.nomo) {
                            Some(Valoro::Objekto(interna)) => format!("<{}>", interna.borrow().klaso.nomo),
                            Some(v) => v.montri_interne(profundo + 1),
                            None => "?".into(),
                        };
                        format!("{}: {v}", k.nomo)
                    })
                    .collect();
                if partoj.is_empty() {
                    format!("{} {{}}", o.klaso.nomo)
                } else {
                    format!("{} {{ {} }}", o.klaso.nomo, partoj.join(", "))
                }
            }
        }
    }
}

impl fmt::Display for Valoro {
    /// Cómo se ve un valor al imprimirlo con `presu`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.montri(0))
    }
}

// ---------- Marcar colecciones con un tipo ----------

/// Revisa que todos los elementos sirvan para el tipo declarado y, si es así,
/// marca la secuencia con ese tipo (convirtiendo 1 → 1.0 si hace falta).
/// - Sin tipo declarado (`listo` a secas): acepta cualquier secuencia.
/// - Si la secuencia ya tenía OTRO tipo: no sirve (`listo<entjero>` no es `listo<teksto>`).
fn marki_sekvencon(s: &Rc<RefCell<Sekvenco>>, deklarita: &Option<Box<Tipo>>) -> bool {
    let Some(t) = deklarita else { return true };
    if let Some(ekzistanta) = &s.borrow().tipo {
        return ekzistanta == t.as_ref();
    }
    let novaj: Option<VecDeque<Valoro>> = s.borrow().eroj.iter().map(|e| e.clone().konverti_al(t)).collect();
    match novaj {
        Some(eroj) => {
            let mut s = s.borrow_mut();
            s.eroj = eroj;
            s.tipo = Some((**t).clone());
            true
        }
        None => false,
    }
}

/// Como `marki_sekvencon`, para conjuntos. Los elementos tienen que ser
/// EXACTAMENTE del tipo (no se convierte 1 → 1.0, porque cambiaría la clave).
fn marki_aron(a: &Rc<RefCell<AroDatumoj>>, deklarita: &Option<Box<Tipo>>) -> bool {
    let Some(t) = deklarita else { return true };
    if let Some(ekzistanta) = &a.borrow().tipo {
        return ekzistanta == t.as_ref();
    }
    let ĉiuj_bonaj = a.borrow().eroj.iter().all(|e| ŝlosilo_estas_de_tipo(e, t));
    if ĉiuj_bonaj {
        a.borrow_mut().tipo = Some((**t).clone());
    }
    ĉiuj_bonaj
}

fn marki_vortaron(v: &Rc<RefCell<VortaroDatumoj>>, deklarita: &Option<Box<(Tipo, Tipo)>>) -> bool {
    let Some(kv) = deklarita else { return true };
    let (kt, vt) = kv.as_ref();
    if let Some(ekzistanta) = &v.borrow().tipo {
        return ekzistanta == kv.as_ref();
    }
    if !v.borrow().ŝlosiloj.iter().all(|k| ŝlosilo_estas_de_tipo(k, kt)) {
        return false;
    }
    let novaj: Option<HashMap<Ŝlosilo, Valoro>> = v
        .borrow()
        .valoroj
        .iter()
        .map(|(k, val)| Some((k.clone(), val.clone().konverti_al(vt)?)))
        .collect();
    match novaj {
        Some(valoroj) => {
            let mut v = v.borrow_mut();
            v.valoroj = valoroj;
            v.tipo = Some((kt.clone(), vt.clone()));
            true
        }
        None => false,
    }
}

/// ¿La clave es exactamente de ese tipo?
pub fn ŝlosilo_estas_de_tipo(ŝlosilo: &Ŝlosilo, tipo: &Tipo) -> bool {
    match ŝlosilo.al_valoro().konverti_al(tipo) {
        Some(v) => v.kiel_ŝlosilo().as_ref() == Some(ŝlosilo),
        None => false,
    }
}
