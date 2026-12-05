#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tipo {
    Entjero,
    Reelo,
    Teksto,
    Bulea,
}

impl Tipo {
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operatoro {
    Aldono,        // +
    Subtraho,      // -
    Multipliko,    // *
    Divido,        // /
    Modulo,        // %
    Egaleco,       // ==
    NeEgaleco,     // !=
    MalpliOlEgaleco, // <=
    MalpliOl,      // <
    PliOlEgaleco,  // >=
    PliOl,         // >
    Kaj,           // &&
    Au,            // ||
    Ne,            // !
}

#[derive(Debug, Clone, PartialEq)]
pub enum Esprimo {
    Entjero(i64),
    Reelo(f64),
    Teksto(String),
    Bulea(bool),
    Nenio,
    Variablo { nomo: String, linio: usize },
    Akvoko { nomo: String, argumentoj: Vec<Esprimo>, linio: usize },
    Unara { op: Operatoro, dekstra: Box<Esprimo>, linio: usize },
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn el_nomo() {
        assert_eq!(Tipo::el_nomo("entjero"), Some(Tipo::Entjero));
        assert_eq!(Tipo::el_nomo("reelo"), Some(Tipo::Reelo));
        assert_eq!(Tipo::el_nomo("teksto"), Some(Tipo::Teksto));
        assert_eq!(Tipo::el_nomo("bulea"), Some(Tipo::Bulea));
        assert_eq!(Tipo::el_nomo("nenio"), None);
    }
}