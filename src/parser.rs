// parser.rs — Sintaksanalizilo: analizador sintáctico.
//
// Recibe la lista de tokens del lexer y construye el AST (árbol de sintaxis).
//
// Glosario breve:
// - sintaksanalizilo = analizador sintáctico
// - esprimo = expresión
// - primara = primaria (literal, variable, paréntesis, llamada)
// - unara / binara = con uno / dos operandos
// - termo = término (sumas y restas)
// - faktoro = factor (multiplicaciones y divisiones)
// - komparo = comparación
// - egaleco = igualdad
// - alvoko = llamada (a una función)
// - argumentoj = argumentos
// - atendata = esperado
// - ricevis = recibió
// - mankas = falta
//
// ---------- Precedencia (de MENOR a MAYOR) ----------
//
// Cada nivel es una función que llama al nivel siguiente (más fuerte).
// Así `1 + 2 * 3` se arma como `1 + (2 * 3)`: el `*` "se agarra" primero
// a sus operandos porque está más abajo en la cadena.
//
//   esprimo  → aŭ
//   aŭ       → kaj     ( ("aŭ" | "||") kaj )*
//   kaj      → egaleco ( ("kaj" | "&&") egaleco )*
//   egaleco  → komparo ( ("==" | "!=") komparo )*
//   komparo  → termo   ( ("<" | "<=" | ">" | ">=") termo )*
//   termo    → faktoro ( ("+" | "-") faktoro )*
//   faktoro  → unara   ( ("*" | "/" | "%") unara )*
//   unara    → ("ne" | "!" | "-") unara | primara
//   primara  → número | texto | vera | malvera | nenio
//            | nombre | nombre "(" argumentoj? ")"
//            | "(" esprimo ")"
//
// Todos los operadores binarios son asociativos a la izquierda:
// `10 - 3 - 2` es `(10 - 3) - 2` = 5, como en matemática.
//
// ---------- Instrucciones (ordonoj) ----------
//
//   programo → ordono* Fino
//   ordono   → estu | funkcio | se | dum | presu | redonu | asigno | esprimo ";"
//   estu     → "estu" NOMO (":" TIPO)? "=" esprimo ";"
//   asigno   → NOMO "=" esprimo ";"
//   presu    → "presu" esprimo ";"
//   se       → "se" esprimo bloko ("alie" (se | bloko))?
//   dum      → "dum" esprimo bloko
//   funkcio  → "funkcio" NOMO "(" (NOMO ":" TIPO ("," NOMO ":" TIPO)*)? ")" (":" TIPO)? bloko
//   redonu   → "redonu" esprimo? ";"           (solo dentro de una funkcio)
//   bloko    → "{" ordono* "}"
//   TIPO     → entjero | reelo | teksto | bulea

use crate::ast::*;
use crate::eraro::Eraro;
use crate::token::{Token, TokenTipo};

/// Tipo de las funciones de cada nivel de precedencia. Se usa para pasarle
/// a `binara` cuál es el nivel siguiente.
type Nivelo = fn(&mut Sintaksanalizilo) -> Result<Esprimo, Eraro>;

pub struct Sintaksanalizilo {
    /// Lista de tokens que se van a analizar. Siempre termina en `Fino`.
    tokenoj: Vec<Token>,
    /// Índice del siguiente token a examinar.
    nuna: usize,
    /// Lista de errores sintácticos encontrados hasta el momento.
    eraroj: Vec<Eraro>,
    /// Cuántas funciones abiertas hay alrededor del código actual.
    /// Si es 0, `redonu` está fuera de una función y es un error.
    /// "funkcia profundo" = "profundidad de funciones".
    funkcia_profundo: usize,
}

impl Sintaksanalizilo {
    /// Crea un nuevo analizador sintáctico con la lista de tokens dada.
    ///
    /// Si la lista no termina en `Fino` (por ejemplo, en un test armado a mano),
    /// se agrega uno. Así `rigardi()` nunca puede leer fuera del vector.
    pub fn nova(mut tokenoj: Vec<Token>) -> Self {
        let mankas_fino = tokenoj.last().map_or(true, |t| t.tipo != TokenTipo::Fino);
        if mankas_fino {
            let linio = tokenoj.last().map_or(1, |t| t.linio);
            tokenoj.push(Token { tipo: TokenTipo::Fino, teksto: String::new(), linio });
        }
        Self { tokenoj, nuna: 0, eraroj: Vec::new(), funkcia_profundo: 0 }
    }

    /// Analiza un programa completo: una lista de instrucciones hasta `Fino`.
    ///
    /// Igual que el lexer, no se detiene en el primer error: lo anota,
    /// salta hasta un punto seguro (`sinkronigi`) y sigue. Así el usuario
    /// ve todos los errores de una vez.
    /// "analizi" significa "analizar".
    pub fn analizi(mut self) -> Result<Vec<Ordono>, Vec<Eraro>> {
        let mut ordonoj = Vec::new();
        while !self.ĉe_fino() {
            let komenco = self.nuna;
            match self.ordono() {
                Ok(o) => ordonoj.push(o),
                Err(e) => self.rekuperi(e, komenco),
            }
        }
        if self.eraroj.is_empty() {
            Ok(ordonoj)
        } else {
            Err(self.eraroj)
        }
    }

    /// Anota un error y deja el parser en un lugar seguro para seguir.
    ///
    /// `komenco` es dónde empezó la instrucción que falló. Si el error ocurrió
    /// sin consumir ningún token, se consume uno a la fuerza: así el parser
    /// siempre avanza y nunca queda en un bucle infinito.
    /// "rekuperi" significa "recuperar".
    fn rekuperi(&mut self, eraro: Eraro, komenco: usize) {
        self.eraroj.push(eraro);
        if self.nuna == komenco {
            self.antaŭeniri();
        }
        self.sinkronigi();
    }

    /// Después de un error, salta tokens hasta un lugar donde probablemente
    /// empieza una instrucción nueva:
    /// - justo después de un `;` o de un `}`;
    /// - delante de una palabra clave que inicia instrucción;
    /// - delante de un `}` (para que el bloque que lo contiene pueda cerrarse).
    /// Si encuentra un `{`, saltea el bloque ENTERO: es el cuerpo de algo que
    /// ya falló (por ejemplo una `funkcio` con parámetros mal escritos), y
    /// analizarlo solo produciría errores falsos.
    /// "sinkronigi" significa "sincronizar".
    fn sinkronigi(&mut self) {
        while !self.ĉe_fino() {
            if self.nuna > 0
                && matches!(self.tokenoj[self.nuna - 1].tipo, TokenTipo::Punktokomo | TokenTipo::DekstraVinkto)
            {
                return;
            }
            match self.rigardi().tipo {
                TokenTipo::Estu
                | TokenTipo::Funkcio
                | TokenTipo::Se
                | TokenTipo::Dum
                | TokenTipo::Presu
                | TokenTipo::Redonu
                | TokenTipo::DekstraVinkto => return,
                TokenTipo::MaldekstraVinkto => {
                    self.transsalti_blokon();
                    return;
                }
                _ => {
                    self.antaŭeniri();
                }
            }
        }
    }

    /// Saltea un bloque `{ ... }` completo, incluyendo bloques anidados.
    /// "transsalti" significa "saltar por encima".
    fn transsalti_blokon(&mut self) {
        let mut profundo = 0;
        while !self.ĉe_fino() {
            match self.antaŭeniri().tipo {
                TokenTipo::MaldekstraVinkto => profundo += 1,
                TokenTipo::DekstraVinkto => {
                    profundo -= 1;
                    if profundo == 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    // ---------- Instrucciones ----------

    /// Una instrucción. Decide cuál según la primera palabra.
    fn ordono(&mut self) -> Result<Ordono, Eraro> {
        match self.rigardi().tipo {
            TokenTipo::Estu => self.estu(),
            TokenTipo::Funkcio => self.funkcio(),
            TokenTipo::Se => self.se(),
            TokenTipo::Dum => self.dum(),
            TokenTipo::Presu => self.presu(),
            TokenTipo::Redonu => self.redonu(),
            _ => self.asigno_aŭ_esprimo(),
        }
    }

    /// `estu nomo = esprimo;` o `estu nomo: tipo = esprimo;`
    fn estu(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.antaŭeniri().linio; // "estu"
        let nomo = self.nomo("Atendis nomon de variablo post 'estu'")?;
        let tipo = if self.kongruas(TokenTipo::Dupunkto) { Some(self.tipo()?) } else { None };
        self.konsumi(TokenTipo::Egala, &format!("Mankas '=' post 'estu {nomo}'"))?;
        let esprimo = self.esprimo()?;
        self.punktokomo()?;
        Ok(Ordono::Estu { nomo, tipo, esprimo, linio })
    }

    /// `presu esprimo;`
    fn presu(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.antaŭeniri().linio; // "presu"
        let esprimo = self.esprimo()?;
        self.punktokomo()?;
        Ok(Ordono::Presu { esprimo, linio })
    }

    /// `se kondiĉo { ... }`, con `alie { ... }` o `alie se ...` opcionales.
    ///
    /// `alie se` no necesita un nodo propio: se guarda como un `alie` cuyo
    /// único contenido es otro `Se`. Así funciona una cadena de cualquier largo.
    fn se(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.antaŭeniri().linio; // "se"
        let kondiĉo = self.esprimo()?;
        let tiam = self.bloko()?;
        let alie = if self.kongruas(TokenTipo::Alie) {
            if self.rigardi().tipo == TokenTipo::Se {
                Some(vec![self.se()?])
            } else {
                Some(self.bloko()?)
            }
        } else {
            None
        };
        Ok(Ordono::Se { kondiĉo, tiam, alie, linio })
    }

    /// `dum kondiĉo { ... }`
    fn dum(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.antaŭeniri().linio; // "dum"
        let kondiĉo = self.esprimo()?;
        let korpo = self.bloko()?;
        Ok(Ordono::Dum { kondiĉo, korpo, linio })
    }

    /// `funkcio nomo(a: entjero, b: teksto): entjero { ... }`
    ///
    /// Los parámetros siempre llevan tipo. El tipo de retorno es opcional:
    /// si no se escribe, la función puede devolver cualquier cosa (o nada).
    fn funkcio(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.antaŭeniri().linio; // "funkcio"
        let nomo = self.nomo("Atendis nomon de funkcio post 'funkcio'")?;
        self.konsumi(TokenTipo::MaldekstraKrampo, &format!("Mankas '(' post 'funkcio {nomo}'"))?;

        let mut parametroj = Vec::new();
        if !self.kongruas(TokenTipo::DekstraKrampo) {
            loop {
                let p_linio = self.rigardi().linio;
                let p_nomo = self.nomo("Atendis nomon de parametro")?;
                self.konsumi(
                    TokenTipo::Dupunkto,
                    &format!("Mankas ':' kaj tipo post parametro '{p_nomo}' (ekz. '{p_nomo}: entjero')"),
                )?;
                let p_tipo = self.tipo()?;
                parametroj.push(Parametro { nomo: p_nomo, tipo: p_tipo, linio: p_linio });
                if !self.kongruas(TokenTipo::Komo) {
                    break;
                }
            }
            self.konsumi(TokenTipo::DekstraKrampo, "Mankas ')' post la parametroj")?;
        }

        let redonas = if self.kongruas(TokenTipo::Dupunkto) { Some(self.tipo()?) } else { None };

        // Mientras se lee el cuerpo, `redonu` está permitido.
        self.funkcia_profundo += 1;
        let korpo = self.bloko();
        self.funkcia_profundo -= 1;

        Ok(Ordono::Funkcio { nomo, parametroj, korpo: korpo?, redonas, linio })
    }

    /// `redonu;` o `redonu esprimo;`
    fn redonu(&mut self) -> Result<Ordono, Eraro> {
        let token = self.antaŭeniri(); // "redonu"
        if self.funkcia_profundo == 0 {
            return Err(Eraro {
                linio: token.linio,
                // "ekster funkcio" = "fuera de una función"
                mesaĝo: "'redonu' nur eblas ene de funkcio".into(),
            });
        }
        let esprimo = if self.rigardi().tipo == TokenTipo::Punktokomo { None } else { Some(self.esprimo()?) };
        self.punktokomo()?;
        Ok(Ordono::Redonu { esprimo, linio: token.linio })
    }

    /// `nomo = esprimo;` (asignación) o `esprimo;` (por ejemplo una llamada).
    ///
    /// No se sabe cuál es hasta ver si después viene un `=`, así que primero
    /// se lee una expresión y después se decide.
    fn asigno_aŭ_esprimo(&mut self) -> Result<Ordono, Eraro> {
        let linio = self.rigardi().linio;
        let esprimo = self.esprimo()?;
        if self.kongruas(TokenTipo::Egala) {
            let Esprimo::Variablo { nomo, .. } = esprimo else {
                return Err(Eraro {
                    linio,
                    // "Oni povas valorizi nur variablon" = "Solo se puede asignar a una variable"
                    mesaĝo: "Oni povas valorizi nur variablon (maldekstre de '=')".into(),
                });
            };
            let valoro = self.esprimo()?;
            self.punktokomo()?;
            return Ok(Ordono::Asigno { nomo, esprimo: valoro, linio });
        }
        self.punktokomo()?;
        Ok(Ordono::EsprimoOrdono { esprimo, linio })
    }

    /// `{ ordono* }`. Devuelve las instrucciones de adentro.
    ///
    /// Un error DENTRO del bloque se anota y se recupera acá mismo, sin salir
    /// del bloque. Así el `}` final se reconoce bien y no aparecen errores
    /// falsos después. (Como `self.eraroj` ya no está vacío, el programa
    /// completo igual se rechaza al final.)
    /// "bloko" significa "bloque".
    fn bloko(&mut self) -> Result<Vec<Ordono>, Eraro> {
        self.konsumi(TokenTipo::MaldekstraVinkto, "Mankas '{' por komenci blokon")?;
        let mut ordonoj = Vec::new();
        while self.rigardi().tipo != TokenTipo::DekstraVinkto && !self.ĉe_fino() {
            let komenco = self.nuna;
            match self.ordono() {
                Ok(o) => ordonoj.push(o),
                Err(e) => self.rekuperi(e, komenco),
            }
        }
        self.konsumi(TokenTipo::DekstraVinkto, "Mankas '}' por fermi la blokon")?;
        Ok(ordonoj)
    }

    // ---------- Piezas pequeñas ----------

    /// Exige un `;` al final de una instrucción.
    fn punktokomo(&mut self) -> Result<(), Eraro> {
        self.konsumi(TokenTipo::Punktokomo, "Mankas ';' ĉe la fino de la ordono").map(|_| ())
    }

    /// Exige un identificador y devuelve su nombre.
    fn nomo(&mut self, mesaĝo: &str) -> Result<String, Eraro> {
        if let TokenTipo::Identigilo(nomo) = &self.rigardi().tipo {
            let nomo = nomo.clone();
            self.antaŭeniri();
            Ok(nomo)
        } else {
            let t = self.rigardi();
            let trovita = if t.tipo == TokenTipo::Fino { "la fino".to_string() } else { format!("'{}'", t.teksto) };
            Err(Eraro { linio: self.eraro_linio(), mesaĝo: format!("{mesaĝo}, sed trovis {trovita}") })
        }
    }

    /// Lee un nombre de tipo: entjero, reelo, teksto o bulea.
    fn tipo(&mut self) -> Result<Tipo, Eraro> {
        let linio = self.rigardi().linio;
        let nomo = self.nomo("Atendis tipon (entjero, reelo, teksto aŭ bulea)")?;
        Tipo::el_nomo(&nomo).ok_or(Eraro {
            linio,
            // "Nekonata tipo" = "Tipo desconocido"
            mesaĝo: format!("Nekonata tipo '{nomo}'. Uzu entjero, reelo, teksto aŭ bulea"),
        })
    }

    /// Analiza la entrada completa como UNA sola expresión.
    ///
    /// Acepta un `;` opcional al final. Si después de la expresión sobra algo
    /// (por ejemplo `1 + 2 3`), es un error. Lo usa la consola interactiva
    /// mientras todavía no existen las instrucciones (`estu`, `se`, `dum`...).
    pub fn analizi_esprimon(&mut self) -> Result<Esprimo, Eraro> {
        let esprimo = self.esprimo()?;
        self.kongruas(TokenTipo::Punktokomo);
        if !self.ĉe_fino() {
            let t = self.rigardi();
            return Err(Eraro {
                linio: t.linio,
                // "Neatendita ... post la esprimo" = "Inesperado ... después de la expresión".
                mesaĝo: format!("Neatendita '{}' post la esprimo", t.teksto),
            });
        }
        Ok(esprimo)
    }

    // ---------- Ayudantes ----------

    /// Mira el token actual sin consumirlo.
    fn rigardi(&self) -> &Token {
        &self.tokenoj[self.nuna]
    }

    /// Indica si el token actual es `Fino`.
    fn ĉe_fino(&self) -> bool {
        self.rigardi().tipo == TokenTipo::Fino
    }

    /// Consume el token actual y lo devuelve. En `Fino` no avanza:
    /// se queda ahí para siempre, así nunca se sale del vector.
    fn antaŭeniri(&mut self) -> Token {
        let token = self.rigardi().clone();
        if !self.ĉe_fino() {
            self.nuna += 1;
        }
        token
    }

    /// Si el token actual es del tipo `atendata`, lo consume y devuelve true.
    fn kongruas(&mut self, atendata: TokenTipo) -> bool {
        if self.rigardi().tipo == atendata {
            self.antaŭeniri();
            true
        } else {
            false
        }
    }

    /// Línea que conviene mostrar en un error sobre el token actual.
    ///
    /// Si el token actual es `Fino`, su línea puede ser una línea vacía después
    /// del código (por el '\n' final). Para "falta algo al final", es más útil
    /// señalar la línea del último token real, que es donde está el problema.
    fn eraro_linio(&self) -> usize {
        if self.ĉe_fino() && self.nuna > 0 {
            self.tokenoj[self.nuna - 1].linio
        } else {
            self.rigardi().linio
        }
    }

    /// Exige que el token actual sea `atendata`. Si lo es, lo consume y lo
    /// devuelve; si no, devuelve un error con `mesaĝo`.
    /// "konsumi" significa "consumir".
    fn konsumi(&mut self, atendata: TokenTipo, mesaĝo: &str) -> Result<Token, Eraro> {
        if self.rigardi().tipo == atendata {
            Ok(self.antaŭeniri())
        } else {
            let t = self.rigardi();
            let trovita = if t.tipo == TokenTipo::Fino { "la fino".to_string() } else { format!("'{}'", t.teksto) };
            Err(Eraro {
                linio: self.eraro_linio(),
                // "trovis" = "encontró"
                mesaĝo: format!("{mesaĝo}, sed trovis {trovita}"),
            })
        }
    }

    // ---------- Expresiones ----------

    /// Punto de entrada de cualquier expresión: empieza por el nivel más débil.
    pub fn esprimo(&mut self) -> Result<Esprimo, Eraro> {
        self.aŭ()
    }

    /// Molde común para TODOS los niveles binarios.
    ///
    /// 1. Lee el operando izquierdo con el nivel siguiente (`sekva`).
    /// 2. Mientras el token actual sea uno de los operadores de este nivel
    ///    (`operatoro` devuelve `Some`), lo consume, lee el operando derecho
    ///    y arma un `Esprimo::Binara`.
    /// El resultado de cada vuelta pasa a ser el lado izquierdo de la siguiente,
    /// y eso es lo que da la asociatividad a la izquierda.
    ///
    /// "sekva" significa "siguiente".
    fn binara(&mut self, sekva: Nivelo, operatoro: fn(&TokenTipo) -> Option<Operatoro>) -> Result<Esprimo, Eraro> {
        let mut maldekstra = sekva(self)?;
        while let Some(op) = operatoro(&self.rigardi().tipo) {
            let linio = self.antaŭeniri().linio; // consume el operador
            let dekstra = sekva(self)?;
            maldekstra = Esprimo::Binara {
                op,
                maldekstra: Box::new(maldekstra),
                dekstra: Box::new(dekstra),
                linio,
            };
        }
        Ok(maldekstra)
    }

    /// `a aŭ b`, `a || b`
    fn aŭ(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::kaj, |t| match t {
            TokenTipo::Au => Some(Operatoro::Au),
            _ => None,
        })
    }

    /// `a kaj b`, `a && b`
    fn kaj(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::egaleco, |t| match t {
            TokenTipo::Kaj => Some(Operatoro::Kaj),
            _ => None,
        })
    }

    /// `a == b`, `a != b`
    fn egaleco(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::komparo, |t| match t {
            TokenTipo::EgalaEgala => Some(Operatoro::Egaleco),
            TokenTipo::NeEgala => Some(Operatoro::NeEgaleco),
            _ => None,
        })
    }

    /// `a < b`, `a <= b`, `a > b`, `a >= b`
    fn komparo(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::termo, |t| match t {
            TokenTipo::Malpli => Some(Operatoro::MalpliOl),
            TokenTipo::MalpliEgala => Some(Operatoro::MalpliOlEgaleco),
            TokenTipo::Pli => Some(Operatoro::PliOl),
            TokenTipo::PliEgala => Some(Operatoro::PliOlEgaleco),
            _ => None,
        })
    }

    /// `a + b`, `a - b`
    fn termo(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::faktoro, |t| match t {
            TokenTipo::Plus => Some(Operatoro::Aldono),
            TokenTipo::Minus => Some(Operatoro::Subtraho),
            _ => None,
        })
    }

    /// `a * b`, `a / b`, `a % b`
    fn faktoro(&mut self) -> Result<Esprimo, Eraro> {
        self.binara(Self::unara, |t| match t {
            TokenTipo::Stelo => Some(Operatoro::Multipliko),
            TokenTipo::Oblikvo => Some(Operatoro::Divido),
            TokenTipo::Procento => Some(Operatoro::Modulo),
            _ => None,
        })
    }

    /// Expresión unaria: `ne x`, `!x`, `-x`, o una expresión primaria.
    ///
    /// Primero MIRA el token y solo lo consume si es un operador unario.
    /// Así no hace falta retroceder, y no hay riesgo de retroceder de más
    /// cuando el token actual es `Fino`.
    ///
    /// Es recursiva para aceptar operadores encadenados: `ne ne vera`, `- -5`.
    fn unara(&mut self) -> Result<Esprimo, Eraro> {
        let op = match self.rigardi().tipo {
            TokenTipo::Ne => Operatoro::Ne,
            TokenTipo::Minus => Operatoro::Negativo,
            _ => return self.primara(),
        };
        let linio = self.antaŭeniri().linio; // consume el operador
        let dekstra = self.unara()?;
        Ok(Esprimo::Unara { op, dekstra: Box::new(dekstra), linio })
    }

    /// Expresión primaria: literales, variables, llamadas y paréntesis.
    fn primara(&mut self) -> Result<Esprimo, Eraro> {
        // Se calcula antes de avanzar: si el token es `Fino`, apunta a la última línea con código.
        let eraro_linio = self.eraro_linio();
        let token = self.antaŭeniri();
        let linio = token.linio;
        match token.tipo {
            TokenTipo::Entjero(n) => Ok(Esprimo::Entjero(n)),
            TokenTipo::Reelo(r) => Ok(Esprimo::Reelo(r)),
            TokenTipo::Teksto(s) => Ok(Esprimo::Teksto(s)),
            TokenTipo::Vera => Ok(Esprimo::Bulea(true)),
            TokenTipo::Malvera => Ok(Esprimo::Bulea(false)),
            TokenTipo::Nenio => Ok(Esprimo::Nenio),

            // Un nombre seguido de "(" es una llamada; si no, es una variable.
            TokenTipo::Identigilo(nomo) => {
                if self.kongruas(TokenTipo::MaldekstraKrampo) {
                    let argumentoj = self.argumentoj()?;
                    Ok(Esprimo::Alvoko { nomo, argumentoj, linio })
                } else {
                    Ok(Esprimo::Variablo { nomo, linio })
                }
            }

            // Paréntesis: "(" esprimo ")". No crean un nodo propio en el AST;
            // solo cambian la forma del árbol: (1 + 2) * 3.
            TokenTipo::MaldekstraKrampo => {
                let interna = self.esprimo()?;
                // "Mankas ')'" = "Falta ')'"
                self.konsumi(TokenTipo::DekstraKrampo, "Mankas ')' post la esprimo")?;
                Ok(interna)
            }

            alia => Err(Eraro {
                linio: eraro_linio,
                // "Atendis esprimon, sed ricevis X" =
                // "Esperaba una expresión, pero recibió X".
                mesaĝo: match alia {
                    TokenTipo::Fino => "Atendis esprimon, sed la fonto finiĝis".into(),
                    _ => format!("Atendis esprimon, sed ricevis '{}'", token.teksto),
                },
            }),
        }
    }

    /// Lee los argumentos de una llamada. El "(" ya fue consumido.
    ///
    /// Acepta `f()`, `f(a)`, `f(a, b, c)`. Consume el ")" final.
    fn argumentoj(&mut self) -> Result<Vec<Esprimo>, Eraro> {
        let mut argumentoj = Vec::new();
        if !self.kongruas(TokenTipo::DekstraKrampo) {
            loop {
                argumentoj.push(self.esprimo()?);
                if !self.kongruas(TokenTipo::Komo) {
                    break;
                }
            }
            self.konsumi(TokenTipo::DekstraKrampo, "Mankas ')' post la argumentoj")?;
        }
        Ok(argumentoj)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::lexer::Leksilo;

    /// Función auxiliar: pasa la fuente por el lexer real y crea el parser.
    /// Así los tests usan tokens tal como los produce el lenguaje (con `Fino`).
    fn analizilo(fonto: &str) -> Sintaksanalizilo {
        Sintaksanalizilo::nova(Leksilo::nova(fonto).skani().unwrap())
    }

    /// Analiza una expresión completa y la muestra con paréntesis explícitos.
    /// Comparar strings como "(1 + (2 * 3))" es mucho más legible que
    /// comparar árboles enteros de `Box<Esprimo>`.
    fn montri(fonto: &str) -> String {
        presi(&analizilo(fonto).analizi_esprimon().unwrap())
    }

    /// Convierte un AST en texto con paréntesis en cada operación.
    fn presi(e: &Esprimo) -> String {
        match e {
            Esprimo::Entjero(n) => n.to_string(),
            Esprimo::Reelo(r) => r.to_string(),
            Esprimo::Teksto(s) => format!("{s:?}"),
            Esprimo::Bulea(b) => if *b { "vera".into() } else { "malvera".into() },
            Esprimo::Nenio => "nenio".into(),
            Esprimo::Variablo { nomo, .. } => nomo.clone(),
            Esprimo::Alvoko { nomo, argumentoj, .. } => {
                let a: Vec<String> = argumentoj.iter().map(presi).collect();
                format!("{nomo}({})", a.join(", "))
            }
            Esprimo::Unara { op, dekstra, .. } => {
                let s = match op { Operatoro::Ne => "ne ", Operatoro::Negativo => "-", _ => "?" };
                format!("({s}{})", presi(dekstra))
            }
            Esprimo::Binara { op, maldekstra, dekstra, .. } => {
                let s = match op {
                    Operatoro::Aldono => "+",
                    Operatoro::Subtraho => "-",
                    Operatoro::Multipliko => "*",
                    Operatoro::Divido => "/",
                    Operatoro::Modulo => "%",
                    Operatoro::Egaleco => "==",
                    Operatoro::NeEgaleco => "!=",
                    Operatoro::MalpliOl => "<",
                    Operatoro::MalpliOlEgaleco => "<=",
                    Operatoro::PliOl => ">",
                    Operatoro::PliOlEgaleco => ">=",
                    Operatoro::Kaj => "kaj",
                    Operatoro::Au => "aŭ",
                    _ => "?",
                };
                format!("({} {s} {})", presi(maldekstra), presi(dekstra))
            }
        }
    }

    // ---------- Primarias y unarias ----------

    #[test]
    fn primara_variablo() {
        assert_eq!(
            analizilo("\n\n\nnomo").primara(),
            Ok(Esprimo::Variablo { nomo: "nomo".into(), linio: 4 })
        );
    }

    #[test]
    fn primara_nenio() {
        assert_eq!(analizilo("nenio").primara(), Ok(Esprimo::Nenio));
    }

    #[test]
    fn primara_eraro() {
        assert_eq!(
            analizilo("\n\n\n\n\n\n+").primara(),
            Err(Eraro { linio: 7, mesaĝo: "Atendis esprimon, sed ricevis '+'".into() })
        );
    }

    #[test]
    fn unara_ne() {
        assert_eq!(
            analizilo("ne vera").unara(),
            Ok(Esprimo::Unara { op: Operatoro::Ne, dekstra: Box::new(Esprimo::Bulea(true)), linio: 1 })
        );
    }

    #[test]
    fn unara_negativo() {
        assert_eq!(
            analizilo("-5").unara(),
            Ok(Esprimo::Unara { op: Operatoro::Negativo, dekstra: Box::new(Esprimo::Entjero(5)), linio: 1 })
        );
    }

    #[test]
    fn unara_ĉenita() {
        assert_eq!(montri("ne ne vera"), "(ne (ne vera))");
        assert_eq!(montri("- -5"), "(-(-5))");
    }

    #[test]
    fn unara_ĉe_fino_ne_paniko() {
        assert!(analizilo("").unara().is_err());
        assert!(analizilo("ne").unara().is_err());
    }

    #[test]
    fn nova_aldonas_finon() {
        let tokenoj = vec![Token { tipo: TokenTipo::Identigilo("x".into()), teksto: "x".into(), linio: 3 }];
        let mut a = Sintaksanalizilo::nova(tokenoj);
        assert!(a.primara().is_ok());
        assert!(a.ĉe_fino());
        assert!(a.primara().is_err());
    }

    // ---------- Precedencia ----------

    /// `*` se aplica antes que `+`.
    #[test]
    fn multipliko_antaŭ_aldono() {
        assert_eq!(montri("1 + 2 * 3"), "(1 + (2 * 3))");
        assert_eq!(montri("1 * 2 + 3"), "((1 * 2) + 3)");
    }

    /// Los operadores del mismo nivel se agrupan de izquierda a derecha.
    #[test]
    fn maldekstra_asocieco() {
        assert_eq!(montri("10 - 3 - 2"), "((10 - 3) - 2)");
        assert_eq!(montri("8 / 4 / 2"), "((8 / 4) / 2)");
    }

    /// Los paréntesis cambian el orden.
    #[test]
    fn krampoj() {
        assert_eq!(montri("(1 + 2) * 3"), "((1 + 2) * 3)");
        assert_eq!(montri("((5))"), "5");
    }

    /// El `-` unario es más fuerte que el binario.
    #[test]
    fn negativo_kaj_subtraho() {
        assert_eq!(montri("-a - b"), "((-a) - b)");
        assert_eq!(montri("2 * -3"), "(2 * (-3))");
    }

    /// Comparaciones por debajo de la aritmética, igualdad por debajo de comparación.
    #[test]
    fn komparoj() {
        assert_eq!(montri("a + 1 < b * 2"), "((a + 1) < (b * 2))");
        assert_eq!(montri("a < b == c >= d"), "((a < b) == (c >= d))");
    }

    /// `kaj` es más fuerte que `aŭ`, y ambos más débiles que las comparaciones.
    #[test]
    fn logikaj() {
        assert_eq!(montri("a aŭ b kaj c"), "(a aŭ (b kaj c))");
        assert_eq!(montri("x > 0 kaj x < 10"), "((x > 0) kaj (x < 10))");
        assert_eq!(montri("ne a kaj b"), "((ne a) kaj b)");
        assert_eq!(montri("a || b && c"), "(a aŭ (b kaj c))");
    }

    // ---------- Llamadas ----------

    #[test]
    fn alvokoj() {
        assert_eq!(montri("saluti()"), "saluti()");
        assert_eq!(montri("sumo(1, 2 * 3, x)"), "sumo(1, (2 * 3), x)");
        assert_eq!(montri("f(g(1)) + 2"), "(f(g(1)) + 2)");
    }

    // ---------- Errores ----------

    #[test]
    fn mankas_dekstra_krampo() {
        let e = analizilo("(1 + 2").analizi_esprimon().unwrap_err();
        assert_eq!(e.mesaĝo, "Mankas ')' post la esprimo, sed trovis la fino");
    }

    #[test]
    fn mankas_krampo_post_argumentoj() {
        let e = analizilo("f(1, 2").analizi_esprimon().unwrap_err();
        assert_eq!(e.mesaĝo, "Mankas ')' post la argumentoj, sed trovis la fino");
    }

    #[test]
    fn mankas_dekstra_operando() {
        let e = analizilo("1 +").analizi_esprimon().unwrap_err();
        assert_eq!(e.mesaĝo, "Atendis esprimon, sed la fonto finiĝis");
    }

    #[test]
    fn restaĵo_post_esprimo() {
        let e = analizilo("1 + 2 3").analizi_esprimon().unwrap_err();
        assert_eq!(e.mesaĝo, "Neatendita '3' post la esprimo");
        // Con ';' al final está bien.
        assert!(analizilo("1 + 2;").analizi_esprimon().is_ok());
    }

    // ---------- Instrucciones ----------

    fn programo(fonto: &str) -> Vec<Ordono> {
        analizilo(fonto).analizi().unwrap()
    }

    fn eraroj(fonto: &str) -> Vec<Eraro> {
        analizilo(fonto).analizi().unwrap_err()
    }

    #[test]
    fn estu_kun_kaj_sen_tipo() {
        let p = programo("estu a = 1;\nestu b: reelo = 2;");
        assert!(matches!(&p[0], Ordono::Estu { nomo, tipo: None, linio: 1, .. } if nomo == "a"));
        assert!(matches!(&p[1], Ordono::Estu { nomo, tipo: Some(Tipo::Reelo), linio: 2, .. } if nomo == "b"));
    }

    #[test]
    fn asigno_kaj_esprimo_ordono() {
        let p = programo("a = a + 1;\nsaluti();");
        assert!(matches!(&p[0], Ordono::Asigno { nomo, .. } if nomo == "a"));
        assert!(matches!(&p[1], Ordono::EsprimoOrdono { esprimo: Esprimo::Alvoko { .. }, .. }));
    }

    #[test]
    fn se_alie_se_alie() {
        let p = programo("se a { presu 1; } alie se b { presu 2; } alie { presu 3; }");
        let Ordono::Se { alie: Some(alie), .. } = &p[0] else { panic!("atendis Se kun alie") };
        assert_eq!(alie.len(), 1);
        assert!(matches!(&alie[0], Ordono::Se { alie: Some(_), .. }));
    }

    #[test]
    fn dum_kaj_bloko() {
        let p = programo("dum i < 3 { presu i; i = i + 1; }");
        assert!(matches!(&p[0], Ordono::Dum { korpo, .. } if korpo.len() == 2));
    }

    #[test]
    fn funkcio_kun_parametroj() {
        let p = programo("funkcio sumo(a: entjero, b: reelo): reelo { redonu a + b; }");
        let Ordono::Funkcio { nomo, parametroj, redonas, korpo, .. } = &p[0] else { panic!() };
        assert_eq!(nomo, "sumo");
        assert_eq!(parametroj.len(), 2);
        assert_eq!(parametroj[1].tipo, Tipo::Reelo);
        assert_eq!(*redonas, Some(Tipo::Reelo));
        assert!(matches!(&korpo[0], Ordono::Redonu { esprimo: Some(_), .. }));
    }

    #[test]
    fn funkcio_sen_parametroj_kaj_redonu_sen_valoro() {
        let p = programo("funkcio f() { redonu; }");
        assert!(matches!(&p[0], Ordono::Funkcio { parametroj, redonas: None, .. } if parametroj.is_empty()));
    }

    #[test]
    fn redonu_ekster_funkcio() {
        assert_eq!(eraroj("redonu 1;")[0].mesaĝo, "'redonu' nur eblas ene de funkcio");
    }

    #[test]
    fn mankas_punktokomo() {
        let e = eraroj("presu 1\npresu 2;");
        assert_eq!(e[0].mesaĝo, "Mankas ';' ĉe la fino de la ordono, sed trovis 'presu'");
    }

    #[test]
    fn nekonata_tipo() {
        assert_eq!(
            eraroj("estu a: nombro = 1;")[0].mesaĝo,
            "Nekonata tipo 'nombro'. Uzu entjero, reelo, teksto aŭ bulea"
        );
    }

    #[test]
    fn parametro_sen_tipo() {
        assert_eq!(
            eraroj("funkcio f(a) { }")[0].mesaĝo,
            "Mankas ':' kaj tipo post parametro 'a' (ekz. 'a: entjero'), sed trovis ')'"
        );
    }

    #[test]
    fn valorizi_al_ne_variablo() {
        assert_eq!(
            eraroj("1 + 2 = 3;")[0].mesaĝo,
            "Oni povas valorizi nur variablon (maldekstre de '=')"
        );
    }

    /// Después de un error, el parser sigue y encuentra los siguientes.
    #[test]
    fn pluraj_eraroj() {
        let e = eraroj("estu = 1;\npresu 2;\nestu b 3;\npresu (;");
        assert_eq!(e.len(), 3);
        assert_eq!(e.iter().map(|e| e.linio).collect::<Vec<_>>(), vec![1, 3, 4]);
    }

    /// Un error dentro de un bloque no genera errores falsos con su `}`.
    #[test]
    fn eraro_en_bloko() {
        let e = eraroj("se vera {\n estu = 1;\n presu 2;\n}\nestu b 3;");
        assert_eq!(e.iter().map(|e| e.linio).collect::<Vec<_>>(), vec![2, 5]);
    }

    /// Si falla la cabecera de una función, su cuerpo se saltea entero
    /// y el error siguiente igual se encuentra.
    #[test]
    fn eraro_en_kapo_de_funkcio() {
        let e = eraroj("funkcio f(x) { redonu x; }\nredonu 3;");
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].mesaĝo, "'redonu' nur eblas ene de funkcio");
        assert_eq!(e[1].linio, 2);
    }

    /// Un `}` suelto produce un solo error y el parser sigue.
    #[test]
    fn sola_dekstra_vinkto() {
        let e = eraroj("}\npresu 1;\nestu = 2;");
        assert_eq!(e.iter().map(|e| e.linio).collect::<Vec<_>>(), vec![1, 3]);
    }

    #[test]
    fn mankas_fermanta_vinkto() {
        assert_eq!(
            eraroj("se vera { presu 1;")[0].mesaĝo,
            "Mankas '}' por fermi la blokon, sed trovis la fino"
        );
    }

    /// Si falta algo al final, el error apunta a la última línea con código,
    /// no a la línea vacía que deja el '\n' final.
    #[test]
    fn eraro_ĉe_fino_montras_lastan_linion() {
        assert_eq!(analizilo("1 +\n").analizi_esprimon().unwrap_err().linio, 1);
        assert_eq!(analizilo("(1 +\n2\n\n").analizi_esprimon().unwrap_err().linio, 2);
    }

    /// Los errores informan la línea correcta en expresiones de varias líneas.
    #[test]
    fn eraro_linio() {
        let e = analizilo("1 +\n2 *\n)").analizi_esprimon().unwrap_err();
        assert_eq!(e.linio, 3);
    }
}
