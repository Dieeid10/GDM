// valoro.rs — Los valores que existen mientras el programa se ejecuta.
//
// El AST describe el código ("sumar 1 y 2"); un `Valoro` es el resultado
// concreto de ejecutarlo ("3").
//
// "valoro" significa "valor".

use crate::ast::Tipo;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Valoro {
    Entjero(i64),
    Reelo(f64),
    Teksto(String),
    Bulea(bool),
    Nenio,
}

impl Valoro {
    /// Nombre del tipo del valor, para mensajes de error.
    pub fn tipo_nomo(&self) -> &'static str {
        match self {
            Valoro::Entjero(_) => "entjero",
            Valoro::Reelo(_) => "reelo",
            Valoro::Teksto(_) => "teksto",
            Valoro::Bulea(_) => "bulea",
            Valoro::Nenio => "nenio",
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
    /// - Cualquier otra combinación devuelve `None` (error de tipo).
    ///
    /// "konverti al" = "convertir a".
    pub fn konverti_al(self, tipo: Tipo) -> Option<Valoro> {
        match (tipo, self) {
            (Tipo::Entjero, v @ Valoro::Entjero(_)) => Some(v),
            (Tipo::Reelo, v @ Valoro::Reelo(_)) => Some(v),
            (Tipo::Reelo, Valoro::Entjero(n)) => Some(Valoro::Reelo(n as f64)),
            (Tipo::Teksto, v @ Valoro::Teksto(_)) => Some(v),
            (Tipo::Bulea, v @ Valoro::Bulea(_)) => Some(v),
            _ => None,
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
        }
    }
}
