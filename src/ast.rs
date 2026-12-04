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