use crate::ast::*;
use crate::lexer::Eraro;
use crate::token::{Token, TokenTipo};

pub struct Sintaksanalizilo {
    /// Lista de tokens que se van a analizar.
    tokenoj: Vec<Token>,
    /// Índice del siguiente token a examinar.
    nuna: usize,
    /// Lista de errores sintácticos encontrados hasta el momento.
    eraroj: Vec<Eraro>,
}

impl Sintaksanalizilo {
    /// Crea un nuevo analizador sintáctico con la lista de tokens dada.
    pub fn nova(tokenoj: Vec<Token>) -> Self {
        Self {
            tokenoj,
            nuna: 0,
            eraroj: Vec::new(),
        }
    }

    fn rigardi(&self) -> &Token {
        &self.tokenoj[self.nuna]
    }

    fn ĉe_fino(&self) -> bool {
        self.rigardi().tipo == TokenTipo::Fino
    }
}