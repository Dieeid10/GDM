// valoro.rs — Los valores que existen mientras el programa se ejecuta.
//
// El AST describe el código ("sumar 1 y 2"); un `Valoro` es el resultado
// concreto de ejecutarlo ("3").
//
// Los objetos se guardan "por referencia": `Rc<RefCell<Objekto>>`.
//   - `Rc` (contador de referencias) permite que varias variables apunten
//     al MISMO objeto. Copiar un Valoro::Objekto copia la flecha, no el objeto.
//   - `RefCell` permite modificar el objeto aunque esté compartido.
// Por eso, después de `estu b = a; b.nomo = "Max";`, también `a.nomo` es "Max".
//
// "valoro" significa "valor"; "objekto" significa "objeto"; "klaso" significa "clase".

use crate::ast::{Kampo, Metodo, Tipo};
use std::cell::RefCell;
use std::collections::HashMap;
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
}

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

impl PartialEq for Valoro {
    /// Igualdad de valores. Dos objetos son iguales solo si son EL MISMO
    /// objeto (misma referencia), no si tienen campos iguales.
    fn eq(&self, alia: &Self) -> bool {
        match (self, alia) {
            (Valoro::Entjero(a), Valoro::Entjero(b)) => a == b,
            (Valoro::Reelo(a), Valoro::Reelo(b)) => a == b,
            (Valoro::Teksto(a), Valoro::Teksto(b)) => a == b,
            (Valoro::Bulea(a), Valoro::Bulea(b)) => a == b,
            (Valoro::Nenio, Valoro::Nenio) => true,
            (Valoro::Objekto(a), Valoro::Objekto(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl Valoro {
    /// Nombre del tipo del valor, para mensajes de error.
    /// Para un objeto es el nombre de su clase.
    pub fn tipo_nomo(&self) -> String {
        match self {
            Valoro::Entjero(_) => "entjero".into(),
            Valoro::Reelo(_) => "reelo".into(),
            Valoro::Teksto(_) => "teksto".into(),
            Valoro::Bulea(_) => "bulea".into(),
            Valoro::Nenio => "nenio".into(),
            Valoro::Objekto(o) => o.borrow().klaso.nomo.clone(),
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

    /// Adapta el valor a un tipo declarado, si se puede.
    ///
    /// - Si ya es de ese tipo, queda igual.
    /// - Un `entjero` se acepta donde se espera `reelo` (5 → 5.0).
    /// - Donde se espera una clase o interfaz se acepta `nenio`, o un objeto
    ///   de esa clase, de una clase hija, o que realice esa interfaz.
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
            (Tipo::Objekto(_), Valoro::Nenio) => Some(Valoro::Nenio),
            (Tipo::Objekto(nomo), Valoro::Objekto(o)) if o.borrow().klaso.estas(nomo) => Some(Valoro::Objekto(o)),
            _ => None,
        }
    }

    /// Valor inicial de un campo sin `= valor`. "defaŭlta" = "por defecto".
    pub fn defaŭlta(tipo: &Tipo) -> Valoro {
        match tipo {
            Tipo::Entjero => Valoro::Entjero(0),
            Tipo::Reelo => Valoro::Reelo(0.0),
            Tipo::Teksto => Valoro::Teksto(String::new()),
            Tipo::Bulea => Valoro::Bulea(false),
            Tipo::Objekto(_) => Valoro::Nenio,
        }
    }
}

impl fmt::Display for Valoro {
    /// Cómo se ve un valor al imprimirlo con `presu`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Valoro::Entjero(n) => write!(f, "{n}"),
            // `{:?}` en f64 siempre muestra la parte decimal: 3.0, no 3.
            // Así se distingue a simple vista un reelo de un entjero.
            Valoro::Reelo(r) => write!(f, "{r:?}"),
            Valoro::Teksto(s) => write!(f, "{s}"),
            Valoro::Bulea(true) => write!(f, "vera"),
            Valoro::Bulea(false) => write!(f, "malvera"),
            Valoro::Nenio => write!(f, "nenio"),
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
                            Some(Valoro::Teksto(s)) => format!("{s:?}"),
                            Some(Valoro::Objekto(interna)) => format!("<{}>", interna.borrow().klaso.nomo),
                            Some(v) => v.to_string(),
                            None => "?".into(),
                        };
                        format!("{}: {v}", k.nomo)
                    })
                    .collect();
                if partoj.is_empty() {
                    write!(f, "{} {{}}", o.klaso.nomo)
                } else {
                    write!(f, "{} {{ {} }}", o.klaso.nomo, partoj.join(", "))
                }
            }
        }
    }
}
