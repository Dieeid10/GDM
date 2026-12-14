// lexer.rs — Leksilo: convertidor léxico. Convierte texto en ladrillos llamados "tokens".
//
// Idea general: recorremos el texto caracter por caracter con dos punteros:
//   - `komenco` (inicio): posición donde comienza el token actual.
//   - `nuna` (ahora): posición del caracter que se está examinando.
// Cuando reconocemos un token completo, lo añadimos a `tokenoj` y movemos
// `komenco` al siguiente caracter al comenzar el siguiente ciclo.
//
// Glosario breve de nombres esperanto usados aquí:
// - leksilo = analizador léxico
// - signo/signoj = caracter/caracteres
// - komenco = inicio
// - nuna = actual
// - linio = línea
// - tokenoj = tokens
// - eraroj = errores
// - antaŭeniri = avanzar
// - rigardi = mirar
// - aldoni = añadir
// - eraro = error
// - teksto = texto
// - nombro = número
// - identigilo = identificador
// - eskapo = escape

use crate::eraro::Eraro;
use crate::token::{ŝlosilvorto, Token, TokenTipo};

/// Convierte texto fuente en una secuencia de tokens y recopila los errores léxicos.
pub struct Leksilo {
    /// Texto fuente dividido en caracteres Unicode para reconocer correctamente
    /// las letras esperanto como ĉ, ĝ, ĥ, ĵ, ŝ y ŭ.
    signoj: Vec<char>,
    /// Índice donde comienza el token que se está leyendo.
    komenco: usize,
    /// Índice del siguiente caracter a examinar.
    nuna: usize,
    /// Línea física actual, empezando en 1.
    linio: usize,
    /// Lista de tokens reconocidos hasta el momento.
    tokenoj: Vec<Token>,
    /// Lista de errores léxicos encontrados hasta el momento.
    eraroj: Vec<Eraro>,
}

impl Leksilo {
    /// Crea un lexer nuevo para el texto fuente recibido.
    ///
    /// Inicializa los índices al principio del texto y comienza a contar desde la línea 1.
    /// "nova" significa "nuevo".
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
    /// "skani" significa "escanear". No se detiene en el primer
    /// error: así el usuario puede corregir varios problemas a la vez.
    pub fn skani(mut self) -> Result<Vec<Token>, Vec<Eraro>> {
        // Línea "shebang": si el archivo empieza con "#!" (ej. `#!/usr/bin/env gdm`),
        // se ignora esa primera línea. Así un .gdm puede ejecutarse como script en Linux.
        if self.signoj.starts_with(&['#', '!']) {
            while self.rigardi() != '\n' && !self.ĉe_fino() {
                self.antaŭeniri();
            }
        }
        while !self.ĉe_fino() {
            // Cada token nuevo comienza donde quedó el puntero actual.
            self.komenco = self.nuna;
            self.skani_tokenon();
        }
        // El token Fino indica al parser que ya no quedan símbolos en la fuente.
        self.tokenoj.push(Token {
            tipo: TokenTipo::Fino,
            teksto: String::new(),
            linio: self.linio,
        });

        // Si no hubo errores léxicos, entrega todos los tokens; si los hubo,
        // no entrega tokens y devuelve únicamente la lista de errores.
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
        // Consume el primer caracter y decide qué tipo de token empieza.
        let c = self.antaŭeniri();
        match c {
            // Signos de agrupación y separación.
            '(' => self.aldoni(TokenTipo::MaldekstraKrampo),
            ')' => self.aldoni(TokenTipo::DekstraKrampo),
            '{' => self.aldoni(TokenTipo::MaldekstraVinkto),
            '}' => self.aldoni(TokenTipo::DekstraVinkto),
            ',' => self.aldoni(TokenTipo::Komo),
            '[' => self.aldoni(TokenTipo::MaldekstraKvadrata),
            ']' => self.aldoni(TokenTipo::DekstraKvadrata),
            // "." (acceso), ".." (rango) o "..=" (rango con el final)
            '.' => {
                let t = if self.kongruas('.') {
                    if self.kongruas('=') { TokenTipo::PunktojEgala } else { TokenTipo::Punktoj }
                } else {
                    TokenTipo::Punkto
                };
                self.aldoni(t)
            }
            ';' => self.aldoni(TokenTipo::Punktokomo),
            ':' => self.aldoni(TokenTipo::Dupunkto),
            '+' => self.aldoni(TokenTipo::Plus),
            '-' => self.aldoni(TokenTipo::Minus),
            '*' => self.aldoni(TokenTipo::Stelo),
            '%' => self.aldoni(TokenTipo::Procento),

            // Símbolos que pueden tener una o dos apariciones: se mira el siguiente
            // caracter para distinguir, por ejemplo, "=" de "==".
            '=' => {
                let t = if self.kongruas('=') {
                    TokenTipo::EgalaEgala
                } else if self.kongruas('>') {
                    TokenTipo::Sago
                } else {
                    TokenTipo::Egala
                };
                self.aldoni(t)
            }
            '&' => {
                if self.kongruas('&') {
                    self.aldoni(TokenTipo::Kaj)
                } else {
                    // "ne ekzistas" = no existe. '&' solo no es válido.
                    self.eraro("'&' sola ne ekzistas. Por 'kaj', uzu 'kaj' aŭ '&&'.".into())
                }
            }
            '|' => {
                if self.kongruas('|') {
                    self.aldoni(TokenTipo::Au)
                } else {
                    // "aŭ" significa "o".
                    self.eraro("'|' sola ne ekzistas. Por 'aŭ', uzu 'aŭ' aŭ '||'.".into())
                }
            }
            '!' => {
                // "!=" es desigualdad y "!" es negación.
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

            // '/' puede ser división (`Oblikvo`) o el inicio de un comentario "//".
            // El comentario continúa hasta el salto de línea y no genera token.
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

            // Las comillas inician una cadena de texto.
            '"' => self.teksto(),

            // Dígitos ASCII inician números; letras y "_" inician identificadores.
            c if c.is_ascii_digit() => self.nombro(),
            c if c.is_alphabetic() || c == '_' => self.identigilo(),

            // Cualquier otro caracter no es parte de la sintaxis léxica conocida.
            c => self.eraro(format!("Neatendita signo: '{c}'")),
        }
    }

    // ---------- Literales ----------

    /// Lee desde la comilla inicial hasta la comilla de cierre y crea un token de texto.
    ///
    /// El valor se arma caracter por caracter para poder interpretar las
    /// secuencias de escape:
    ///   \"  comilla        \\  barra invertida
    ///   \n  salto de línea \t  tabulación
    ///   \r  retorno de carro
    /// Permite saltos de línea reales dentro del literal e informa un error si no
    /// existe la comilla de cierre o si aparece un escape desconocido.
    fn teksto(&mut self) {
        // Línea donde empieza el texto: si no se cierra, el error apunta acá,
        // que es donde el usuario tiene que mirar.
        let komenca_linio = self.linio;
        let mut valoro = String::new();

        loop {
            if self.ĉe_fino() {
                // "ne fermita" significa "no cerrado"; falta la comilla final.
                self.eraroj.push(Eraro {
                    linio: komenca_linio,
                    mesaĝo: "Teksto ne fermita: mankas '\"'.".into(),
                });
                return;
            }
            let c = self.antaŭeniri();
            match c {
                '"' => break, // la comilla de cierre
                '\n' => {
                    self.linio += 1;
                    valoro.push('\n');
                }
                '\\' => {
                    if self.ĉe_fino() {
                        // El archivo terminó justo después de '\': el bucle
                        // informará el texto no cerrado en la próxima vuelta.
                        continue;
                    }
                    let eskapo = self.antaŭeniri();
                    match eskapo {
                        'n' => valoro.push('\n'),
                        't' => valoro.push('\t'),
                        'r' => valoro.push('\r'),
                        '"' => valoro.push('"'),
                        '\\' => valoro.push('\\'),
                        alia => {
                            if alia == '\n' {
                                self.linio += 1;
                            }
                            // "nekonata eskapo" = escape desconocido.
                            self.eraro(format!("Nekonata eskapo: '\\{alia}'"));
                        }
                    }
                }
                alia => valoro.push(alia),
            }
        }

        self.aldoni(TokenTipo::Teksto(valoro));
    }

    /// Lee una secuencia numérica entera o decimal y crea el correspondiente token numérico.
    ///
    /// Solo interpreta una parte decimal cuando hay al menos un dígito después del punto.
    fn nombro(&mut self) {
        let mut havas_punkton = false;
        // Primero se leen todos los dígitos de la parte entera.
        while self.rigardi().is_ascii_digit() {
            self.antaŭeniri();
        }
        // Parte decimal: solo se acepta si después del '.' viene un dígito.
        // Así, "5." conserva el punto como un símbolo separado.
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
                // "tro granda" significa "demasiado grande".
                Err(_) => self.eraro(format!("Entjero tro granda: '{}'", teksto)),
            }
        }
    }

    /// Lee un nombre, lo normaliza al sistema de letras esperanto con acento y clasifica palabras clave.
    ///
    /// Los nombres pueden contener caracteres alfanuméricos y guiones bajos. Las formas escritas
    /// con el sistema x, como `cxiuj`, se convierten a su representación con superíndices.
    ///
    /// Ojo: la conversión se aplica a TODO identificador. Como el esperanto no usa
    /// la letra x, es correcto, pero un nombre como `flux` se convierte en `flŭ`.
    fn identigilo(&mut self) {
        // Un identificador puede contener letras Unicode, dígitos y guiones bajos.
        while self.rigardi().is_alphanumeric() || self.rigardi() == '_' {
            self.antaŭeniri();
        }
        // Normaliza cx→ĉ, gx→ĝ, etc.: "cxiuj" y "ĉiuj" son el mismo identificador,
        // y "aux" llega a `ŝlosilvorto` ya convertido en "aŭ".
        let vorto = x_sistemo_al_supersignoj(&self.nuna_teksto());
        // `ŝlosilvorto` busca una palabra reservada; si no existe, crea un identificador.
        let tipo = ŝlosilvorto(&vorto).unwrap_or(TokenTipo::Identigilo(vorto));
        self.aldoni(tipo);
    }

    // ---------- Ayudantes ----------

    /// Indica si el puntero ya pasó la última posición del texto fuente.
    /// "ĉe_fino" significa "al final".
    fn ĉe_fino(&self) -> bool {
        self.nuna >= self.signoj.len()
    }

    /// Consume el caracter actual y lo devuelve.
    /// "antaŭeniri" significa "avanzar".
    fn antaŭeniri(&mut self) -> char {
        let c = self.signoj[self.nuna];
        self.nuna += 1;
        c
    }

    /// Mira el caracter actual SIN consumirlo.
    /// Si ya no quedan caracteres, devuelve el caracter nulo '\0'.
    fn rigardi(&self) -> char {
        self.signoj.get(self.nuna).copied().unwrap_or('\0')
    }

    /// Mira el caracter situado inmediatamente después del actual sin consumirlo.
    /// "sekvan" significa "siguiente".
    fn rigardi_sekvan(&self) -> char {
        self.signoj.get(self.nuna + 1).copied().unwrap_or('\0')
    }

    /// Si el caracter actual es `atendata`, lo consume y devuelve true.
    /// "kongruas" significa "coincide"; "atendata" significa "esperado".
    fn kongruas(&mut self, atendata: char) -> bool {
        if self.rigardi() == atendata {
            self.nuna += 1;
            true
        } else {
            false
        }
    }

    /// Devuelve el texto comprendido desde el inicio del token actual hasta el puntero actual.
    /// Se usa para guardar el texto original en `Token.teksto`.
    fn nuna_teksto(&self) -> String {
        self.signoj[self.komenco..self.nuna].iter().collect()
    }

    /// Agrega un token a la lista usando el texto y la línea correspondientes al token actual.
    /// "aldoni" significa "añadir".
    fn aldoni(&mut self, tipo: TokenTipo) {
        let teksto = self.nuna_teksto();
        self.tokenoj.push(Token { tipo, teksto, linio: self.linio });
    }

    /// Registra un error léxico junto con la línea donde fue encontrado.
    /// "mesaĝo" significa "mensaje".
    fn eraro(&mut self, mesaĝo: String) {
        self.eraroj.push(Eraro { linio: self.linio, mesaĝo });
    }
}

/// cx→ĉ, gx→ĝ, hx→ĥ, jx→ĵ, sx→ŝ, ux→ŭ (y mayúsculas).
/// El esperanto no usa la letra x, así que no hay ambigüedad.
///
/// Convierte el sistema x a las letras con superíndices que usa Esperanto.
/// Por ejemplo:
/// - cx → ĉ
/// - gx → ĝ
/// - ux → ŭ
pub fn x_sistemo_al_supersignoj(vorto: &str) -> String {
    let mut rezulto = String::with_capacity(vorto.len());
    let mut signoj = vorto.chars().peekable();
    while let Some(c) = signoj.next() {
        // Solo reemplaza una letra seguida de x/X.
        // `anstataŭo` significa "reemplazo".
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

// ---------- Pruebas / Testoj ----------
// "testoj" significa "pruebas".
// Ejecutarlas con: cargo test

#[cfg(test)]
mod testoj {
    use super::*;
    // Importa todas las variantes de TokenTipo para escribir las pruebas de forma breve.
    use TokenTipo::*;

    /// Función auxiliar: analiza una fuente y devuelve solo los tipos de sus tokens.
    fn tipoj(fonto: &str) -> Vec<TokenTipo> {
        Leksilo::nova(fonto).skani().unwrap().into_iter().map(|t| t.tipo).collect()
    }

    /// Comprueba que "estu" (establecer) reconozca el nombre, "=" y el número.
    #[test]
    fn deklaro_de_variablo() {
        assert_eq!(
            tipoj("estu x = 5;"),
            vec![Estu, Identigilo("x".into()), Egala, Entjero(5), Punktokomo, Fino]
        );
    }

    /// Comprueba los literales entero y real.
    #[test]
    fn tipoj_de_nombroj() {
        assert_eq!(tipoj("7 7.5"), vec![Entjero(7), Reelo(7.5), Fino]);
    }

    /// Comprueba operadores de igualdad y comparación con uno o dos caracteres.
    #[test]
    fn simboloj_de_du_signoj() {
        assert_eq!(
            tipoj("== != >= <= > <"),
            vec![EgalaEgala, NeEgala, PliEgala, MalpliEgala, Pli, Malpli, Fino]
        );
    }

    /// Comprueba operadores lógicos: "kaj" (y), "aŭ" (o) y "ne" (no).
    #[test]
    fn simboloj_logikaj() {
        assert_eq!(tipoj("&& || ne !"), vec![Kaj, Au, Ne, Ne, Fino]);
    }

    /// Comprueba todas las palabras reservadas esperanto.
    #[test]
    fn ŝlosilvortoj() {
        assert_eq!(
            tipoj("se alie dum funkcio redonu vera malvera nenio kaj aŭ ne presu"),
            vec![Se, Alie, Dum, Funkcio, Redonu, Vera, Malvera, Nenio, Kaj, Au, Ne, Presu, Fino]
        );
    }

    /// La línea "#!" del principio se ignora; en otro lugar, '#' sigue siendo un error.
    #[test]
    fn shebang() {
        assert_eq!(tipoj("#!/usr/bin/env gdm\npresu 1;"), vec![Presu, Entjero(1), Punktokomo, Fino]);
        let t = Leksilo::nova("#!/usr/bin/env gdm\npresu 1;").skani().unwrap();
        assert_eq!(t[0].linio, 2);
        assert!(Leksilo::nova("presu 1;\n#!x").skani().is_err());
    }

    /// Palabras clave de clases e interfaces.
    #[test]
    fn klasaj_ŝlosilvortoj() {
        assert_eq!(
            tipoj("klaso interfaco etendas realigas mem nova konstruilo patro"),
            vec![Klaso, Interfaco, Etendas, Realigas, Mem, Nova, Konstruilo, Patro, Fino]
        );
    }

    /// Corchetes, rangos y la flecha de `kongruu`.
    #[test]
    fn kolektaj_simboloj() {
        assert_eq!(
            tipoj("[ ] 0..10 1..=5 a.b => por en elekto kongruu"),
            vec![
                MaldekstraKvadrata, DekstraKvadrata,
                Entjero(0), Punktoj, Entjero(10),
                Entjero(1), PunktojEgala, Entjero(5),
                Identigilo("a".into()), Punkto, Identigilo("b".into()),
                Sago, Por, En, Elekto, Kongruu, Fino
            ]
        );
        // Un decimal sigue funcionando, y "1..2" no se confunde con "1." + ".2".
        assert_eq!(tipoj("1.5"), vec![Reelo(1.5), Fino]);
    }

    /// Comprueba la equivalencia entre el sistema x y las letras esperanto.
    #[test]
    fn x_sistemo() {
        // "aux" es la misma palabra clave que "aŭ"
        assert_eq!(tipoj("aux"), vec![Au, Fino]);
        // "cxiuj" y "ĉiuj" son el mismo identificador
        assert_eq!(tipoj("cxiuj"), tipoj("ĉiuj"));
    }

    /// Comprueba cadenas de texto y números decimales.
    #[test]
    fn teksto_kaj_decimaloj() {
        assert_eq!(
            tipoj(r#"presu "Saluton, mondo!"; 3.14"#),
            vec![Presu, Teksto("Saluton, mondo!".into()), Punktokomo, Reelo(3.14), Fino]
        );
    }

    /// Comprueba las secuencias de escape dentro de un texto.
    #[test]
    fn eskapoj() {
        assert_eq!(
            tipoj(r#""li diris \"saluton\"\n\tkaj \\ foriris""#),
            vec![Teksto("li diris \"saluton\"\n\tkaj \\ foriris".into()), Fino]
        );
    }

    /// Un escape desconocido es un error, pero el lexer sigue leyendo.
    #[test]
    fn nekonata_eskapo() {
        let eraroj = Leksilo::nova(r#""\q" estu"#).skani().unwrap_err();
        assert_eq!(eraroj.len(), 1);
        assert_eq!(eraroj[0].mesaĝo, "Nekonata eskapo: '\\q'");
    }

    /// Un texto que termina en '\' sin cerrar se informa como no cerrado, sin pánico.
    #[test]
    fn teksto_finiĝas_per_eskapo() {
        let eraroj = Leksilo::nova("\"abc\\").skani().unwrap_err();
        assert_eq!(eraroj.len(), 1);
        assert_eq!(eraroj[0].mesaĝo, "Teksto ne fermita: mankas '\"'.");
    }

    /// Un texto no cerrado informa la línea donde EMPIEZA, no donde termina el archivo.
    #[test]
    fn ne_fermita_teksto_montras_komencan_linion() {
        let eraroj = Leksilo::nova("estu a = 1;\n\"abc\nd\ne").skani().unwrap_err();
        assert_eq!(eraroj[0].linio, 2);
    }

    /// Comprueba que un comentario se ignore y que el token siguiente conserve la línea 2.
    #[test]
    fn komentoj_kaj_linioj() {
        let tokenoj = Leksilo::nova("// komento\nestu a = 1;").skani().unwrap();
        assert_eq!(tokenoj[0].tipo, Estu);
        assert_eq!(tokenoj[0].linio, 2);
    }

    /// Comprueba que el lexer informe varios errores y conserve sus líneas.
    #[test]
    fn eraroj() {
        let eraroj = Leksilo::nova("estu x = @;\n\"ne fermita").skani().unwrap_err();
        assert_eq!(eraroj.len(), 2);
        assert_eq!(eraroj[0].linio, 1);
        assert_eq!(eraroj[1].linio, 2);
    }
}
