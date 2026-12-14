// eraro.rs — Errores compartidos por todas las etapas del compilador.
//
// El lexer, el parser y (más adelante) el intérprete informan sus problemas
// con este mismo tipo, así los mensajes al usuario tienen siempre el mismo formato.
//
// "eraro" significa "error"; "mesaĝo" significa "mensaje".

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Eraro {
    /// Línea de la fuente donde se produjo el error.
    /// "linio" significa "línea" en Esperanto.
    pub linio: usize,
    /// Descripción legible del problema encontrado.
    pub mesaĝo: String,
}

impl Eraro {
    /// Atajo para crear un error. "nova" significa "nuevo".
    pub fn nova(linio: usize, mesaĝo: impl Into<String>) -> Eraro {
        Eraro { linio, mesaĝo: mesaĝo.into() }
    }
}

impl fmt::Display for Eraro {
    /// Representa el error con su número de línea para mostrarlo al usuario.
    /// Ejemplo: "[linio 3] Eraro: Teksto ne fermita".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[linio {}] Eraro: {}", self.linio, self.mesaĝo)
    }
}
