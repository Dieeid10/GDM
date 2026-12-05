// lexer.rs — Leksilo: convierte texto en tokens.
//
// Idea general: recorremos el texto caracter por caracter con dos "punteros":
//   - `komenco`: donde empieza el token actual
//   - `nuna`:    el caracter que estamos mirando ahora
// Cuando reconocemos un token completo, lo guardamos y movemos `komenco`.

use crate::token::{ŝlosilvorto, Token, TokenTipo};

#[derive(Debug, Clone, PartialEq)]
pub struct Eraro {
    /// Línea de la fuente donde se produjo el error.
    pub linio: usize,
    /// Descripción legible del problema encontrado.
    pub mesaĝo: String,
}

impl std::fmt::Display for Eraro {
    /// Representa el error con su número de línea para mostrarlo al usuario.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[linio {}] Eraro: {}", self.linio, self.mesaĝo)
    }
}

/// Convierte texto fuente en una secuencia de tokens y recopila los errores léxicos.
pub struct Leksilo {
    signoj: Vec<char>, // usamos Vec<char> (no bytes) para soportar ĉ ĝ ĥ ĵ ŝ ŭ sin dolor
    komenco: usize,
    nuna: usize,
    linio: usize,
    tokenoj: Vec<Token>,
    eraroj: Vec<Eraro>,
}

impl Leksilo {
    /// Crea un lexer nuevo para el texto fuente recibido.
    ///
    /// Inicializa los índices al principio del texto y comienza a contar desde la línea 1.
    pub fn nova(fonto: &str) -> Self {
        Leksilo {
            signoj: fonto.chars().collect(),
            komenco: 0,
            nuna: 0,
            linio: 1,
            tokenoj: Vec::new(),
            eraroj: Vec::new(),
        }
    }

    /// Recorre todo el texto. Devuelve los tokens, o la lista de errores.
    /// No frenamos en el primer error: así el usuario ve todos juntos.
    pub fn skani(mut self) -> Result<Vec<Token>, Vec<Eraro>> {
        while !self.ĉe_fino() {
            self.komenco = self.nuna;
            self.skani_tokenon();
        }
        self.tokenoj.push(Token {
            tipo: TokenTipo::Fino,
            teksto: String::new(),
            linio: self.linio,
        });

        if self.eraroj.is_empty() {
            Ok(self.tokenoj)
        } else {
            Err(self.eraroj)
        }
    }

    /// Clasifica y consume el siguiente token empezando en el puntero actual.
    ///
    /// Revisa símbolos, literales, comentarios, espacios y caracteres desconocidos.
    fn skani_tokenon(&mut self) {
        let c = self.antaŭeniri();
        match c {
            '(' => self.aldoni(TokenTipo::MaldekstraKrampo),
            ')' => self.aldoni(TokenTipo::DekstraKrampo),
            '{' => self.aldoni(TokenTipo::MaldekstraVinkto),
            '}' => self.aldoni(TokenTipo::DekstraVinkto),
            ',' => self.aldoni(TokenTipo::Komo),
            '.' => self.aldoni(TokenTipo::Punkto),
            ';' => self.aldoni(TokenTipo::Punktokomo),
            ':' => self.aldoni(TokenTipo::Dupunkto),
            '+' => self.aldoni(TokenTipo::Plus),
            '-' => self.aldoni(TokenTipo::Minus),
            '*' => self.aldoni(TokenTipo::Stelo),
            '%' => self.aldoni(TokenTipo::Procento),

            // Simbolos que pueden ser de 1 o 2 caracteres: miramos el siguiente.
            '=' => {
                let t = if self.kongruas('=') { TokenTipo::EgalaEgala } else { TokenTipo::Egala };
                self.aldoni(t)
            }
            '&' => {
                if self.kongruas('&') {
                    self.aldoni(TokenTipo::Kaj)
                } else {
                    self.eraro("'&' sola ne ekzistas. Por 'kaj', uzu 'kaj' aŭ '&&'.".into())
                }
            }
            '|' => {
                if self.kongruas('|') {
                    self.aldoni(TokenTipo::Au)
                } else {
                    self.eraro("'|' sola ne ekzistas. Por 'aŭ', uzu 'aŭ' aŭ '||'.".into())
                }
            }
            '!' => {
                if self.kongruas('=') {
                    self.aldoni(TokenTipo::NeEgala)
                } else {
                    self.aldoni(TokenTipo::Ne)
                }
            }
            '>' => {
                let t = if self.kongruas('=') { TokenTipo::PliEgala } else { TokenTipo::Pli };
                self.aldoni(t)
            }
            '<' => {
                let t = if self.kongruas('=') { TokenTipo::MalpliEgala } else { TokenTipo::Malpli };
                self.aldoni(t)
            }

            // '/' puede ser division o el inicio de un comentario "//".
            '/' => {
                if self.kongruas('/') {
                    while self.rigardi() != '\n' && !self.ĉe_fino() {
                        self.antaŭeniri();
                    }
                } else {
                    self.aldoni(TokenTipo::Oblikvo)
                }
            }

            // Espacios: se ignoran. Saltos de línea: solo cuentan la línea.
            ' ' | '\r' | '\t' => {}
            '\n' => self.linio += 1,

            '"' => self.teksto(),

            c if c.is_ascii_digit() => self.nombro(),
            c if c.is_alphabetic() || c == '_' => self.identigilo(),

            c => self.eraro(format!("Neatendita signo: '{c}'")),
        }
    }

    // ---------- Literales ----------

    /// Lee desde la comilla inicial hasta la comilla de cierre y crea un token de texto.
    ///
    /// Permite saltos de línea dentro del literal y informa un error si no existe el cierre.
    fn teksto(&mut self) {
        while self.rigardi() != '"' && !self.ĉe_fino() {
            if self.rigardi() == '\n' {
                self.linio += 1;
            }
            self.antaŭeniri();
        }
        if self.ĉe_fino() {
            self.eraro("Teksto ne fermita: mankas '\"'.".into());
            return;
        }
        self.antaŭeniri(); // la comilla de cierre

        // El valor es lo que está entre las comillas.
        let valoro: String = self.signoj[self.komenco + 1..self.nuna - 1].iter().collect();
        self.aldoni(TokenTipo::Teksto(valoro));
    }

    /// Lee una secuencia numérica entera o decimal y crea el correspondiente token numérico.
    ///
    /// Solo interpreta una parte decimal cuando hay al menos un dígito después del punto.
    fn nombro(&mut self) {
        let mut havas_punkton = false;
        while self.rigardi().is_ascii_digit() {
            self.antaŭeniri();
        }
        // Parte decimal: solo si después del '.' viene un dígito (así "5." no se come el punto).
        if self.rigardi() == '.' && self.rigardi_sekvan().is_ascii_digit() {
            havas_punkton = true;
            self.antaŭeniri();
            while self.rigardi().is_ascii_digit() {
                self.antaŭeniri();
            }
        }
        let teksto = self.nuna_teksto();
        if havas_punkton {
            let valoro: f64 = teksto.parse().expect("ciferoj ĉiam estas valida nombro");
            self.aldoni(TokenTipo::Reelo(valoro));
        } else {
            match teksto.parse::<i64>() {
                Ok(valoro) => self.aldoni(TokenTipo::Entjero(valoro)),
                Err(_) => self.eraro(format!("Entjero tro granda: '{}'", teksto)),
            }
        }
    }

    /// Lee un nombre, lo normaliza al sistema de letras esperanto con acento y clasifica palabras clave.
    ///
    /// Los nombres pueden contener caracteres alfanuméricos y guiones bajos. Las formas escritas
    /// con el sistema x, como `cxiuj`, se convierten a su representación con superíndices.
    fn identigilo(&mut self) {
        while self.rigardi().is_alphanumeric() || self.rigardi() == '_' {
            self.antaŭeniri();
        }
        // Normalizamos el sistema x: "cxiuj" y "ĉiuj" son el MISMO nombre.
        let vorto = x_sistemo_al_supersignoj(&self.nuna_teksto());
        let tipo = ŝlosilvorto(&vorto).unwrap_or(TokenTipo::Identigilo(vorto));
        self.aldoni(tipo);
    }

    // ---------- Ayudantes ----------

    /// Indica si el puntero ya pasó la última posición del texto fuente.
    fn ĉe_fino(&self) -> bool {
        self.nuna >= self.signoj.len()
    }

    /// Consume el caracter actual y lo devuelve.
    fn antaŭeniri(&mut self) -> char {
        let c = self.signoj[self.nuna];
        self.nuna += 1;
        c
    }

    /// Mira el caracter actual SIN consumirlo.
    fn rigardi(&self) -> char {
        self.signoj.get(self.nuna).copied().unwrap_or('\0')
    }

    /// Mira el caracter situado inmediatamente después del actual sin consumirlo.
    fn rigardi_sekvan(&self) -> char {
        self.signoj.get(self.nuna + 1).copied().unwrap_or('\0')
    }

    /// Si el caracter actual es `atendita`, lo consume y devuelve true.
    fn kongruas(&mut self, atendita: char) -> bool {
        if self.rigardi() == atendita {
            self.nuna += 1;
            true
        } else {
            false
        }
    }

    /// Devuelve el texto comprendido desde el inicio del token actual hasta el puntero actual.
    fn nuna_teksto(&self) -> String {
        self.signoj[self.komenco..self.nuna].iter().collect()
    }

    /// Agrega un token a la lista usando el texto y la línea correspondientes al token actual.
    fn aldoni(&mut self, tipo: TokenTipo) {
        let teksto = self.nuna_teksto();
        self.tokenoj.push(Token { tipo, teksto, linio: self.linio });
    }

    /// Registra un error léxico junto con la línea donde fue encontrado.
    fn eraro(&mut self, mesaĝo: String) {
        self.eraroj.push(Eraro { linio: self.linio, mesaĝo });
    }
}

/// cx→ĉ, gx→ĝ, hx→ĥ, jx→ĵ, sx→ŝ, ux→ŭ (y mayúsculas).
/// El esperanto no usa la letra x, así que no hay ambigüedad.
pub fn x_sistemo_al_supersignoj(vorto: &str) -> String {
    let mut rezulto = String::with_capacity(vorto.len());
    let mut signoj = vorto.chars().peekable();
    while let Some(c) = signoj.next() {
        let anstataŭo = match (c, signoj.peek()) {
            ('c', Some('x' | 'X')) => Some('ĉ'),
            ('g', Some('x' | 'X')) => Some('ĝ'),
            ('h', Some('x' | 'X')) => Some('ĥ'),
            ('j', Some('x' | 'X')) => Some('ĵ'),
            ('s', Some('x' | 'X')) => Some('ŝ'),
            ('u', Some('x' | 'X')) => Some('ŭ'),
            ('C', Some('x' | 'X')) => Some('Ĉ'),
            ('G', Some('x' | 'X')) => Some('Ĝ'),
            ('H', Some('x' | 'X')) => Some('Ĥ'),
            ('J', Some('x' | 'X')) => Some('Ĵ'),
            ('S', Some('x' | 'X')) => Some('Ŝ'),
            ('U', Some('x' | 'X')) => Some('Ŭ'),
            _ => None,
        };
        match anstataŭo {
            Some(s) => {
                rezulto.push(s);
                signoj.next(); // saltamos la x
            }
            None => rezulto.push(c),
        }
    }
    rezulto
}

// ---------- Tests ----------
// Correlos con: cargo test

#[cfg(test)]
mod testoj {
    use super::*;
    use TokenTipo::*;

    fn tipoj(fonto: &str) -> Vec<TokenTipo> {
        Leksilo::nova(fonto).skani().unwrap().into_iter().map(|t| t.tipo).collect()
    }

    #[test]
    fn deklaro_de_variablo() {
        assert_eq!(
            tipoj("estu x = 5;"),
            vec![Estu, Identigilo("x".into()), Egala, Entjero(5), Punktokomo, Fino]
        );
    }

    #[test]
    fn tipoj_de_nombroj() {
        assert_eq!(
            tipoj("7 7.5"),
            vec![Entjero(7), Reelo(7.5), Fino]
        );
    }

    #[test]
    fn simboloj_de_du_signoj() {
        assert_eq!(
            tipoj("== != >= <= > <"),
            vec![EgalaEgala, NeEgala, PliEgala, MalpliEgala, Pli, Malpli, Fino]
        );
    }

    #[test]
    fn simboloj_logikaj() {
        assert_eq!(
            tipoj("&& || ne !"),
            vec![Kaj, Au, Ne, Ne, Fino]
        );
    }

    #[test]
    fn ŝlosilvortoj() {
        assert_eq!(
            tipoj("se alie dum funkcio redonu vera malvera nenio kaj aŭ ne presu"),
            vec![Se, Alie, Dum, Funkcio, Redonu, Vera, Malvera, Nenio, Kaj, Au, Ne, Presu, Fino]
        );
    }

    #[test]
    fn x_sistemo() {
        // "aux" es la misma palabra clave que "aŭ"
        assert_eq!(tipoj("aux"), vec![Au, Fino]);
        // "cxiuj" y "ĉiuj" son el mismo identificador
        assert_eq!(tipoj("cxiuj"), tipoj("ĉiuj"));
    }

    #[test]
    fn teksto_kaj_decimaloj() {
        assert_eq!(
            tipoj(r#"presu "Saluton, mondo!"; 3.14"#),
            vec![Presu, Teksto("Saluton, mondo!".into()), Punktokomo, Reelo(3.14), Fino]
        );
    }

    #[test]
    fn komentoj_kaj_linioj() {
        let tokenoj = Leksilo::nova("// komento\nestu a = 1;").skani().unwrap();
        assert_eq!(tokenoj[0].tipo, Estu);
        assert_eq!(tokenoj[0].linio, 2);
    }

    #[test]
    fn eraroj() {
        let eraroj = Leksilo::nova("estu x = @;\n\"ne fermita").skani().unwrap_err();
        assert_eq!(eraroj.len(), 2);
        assert_eq!(eraroj[0].linio, 1);
    }
}
