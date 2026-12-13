// interpretilo.rs — Interpretilo: el intérprete. Recorre el AST y lo ejecuta.
//
// Idea general:
//   - `plenumi` ejecuta una instrucción (Ordono).
//   - `taksi` calcula el valor de una expresión (Esprimo).
//   - Las variables viven en una pila de "medioj" (ámbitos): cada bloque
//     `{ }` agrega uno al entrar y lo saca al salir. Así una variable creada
//     dentro de un `se` desaparece al terminar el `se`.
//   - Las funciones se guardan aparte, en `funkcioj`.
//
// Glosario breve:
// - interpretilo = intérprete
// - plenumi = ejecutar, cumplir
// - taksi = evaluar, estimar
// - medio/medioj = entorno/entornos (ámbitos de variables)
// - difino = definición
// - alvoko = llamada
// - redono = devolución (de redoni = devolver)
// - eligo = salida (adonde se imprime)
// - profundo = profundidad
// - rultempa = en tiempo de ejecución

use crate::ast::*;
use crate::eraro::Eraro;
use crate::valoro::Valoro;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::rc::Rc;

/// Una variable guardada: su valor actual y, si se declaró, su tipo.
/// Si tiene tipo, toda asignación nueva se chequea contra él.
struct Variablo {
    valoro: Valoro,
    tipo: Option<Tipo>,
}

/// Una función definida por el usuario.
/// Se guarda en un `Rc` para poder llamarla sin copiar todo su cuerpo.
struct Difino {
    nomo: String,
    parametroj: Vec<Parametro>,
    korpo: Vec<Ordono>,
    redonas: Option<Tipo>,
}

/// Motivos por los que se interrumpe la ejecución normal de instrucciones.
///
/// `redonu` no es un error, pero tiene que "saltar" hacia afuera atravesando
/// todos los `se` y `dum` hasta llegar a la función. Usar el mismo canal que
/// los errores (`Err`) permite hacerlo con el operador `?`.
/// "interrompo" significa "interrupción".
enum Interrompo {
    Eraro(Eraro),
    Redono(Valoro, usize),
}

impl From<Eraro> for Interrompo {
    fn from(e: Eraro) -> Self {
        Interrompo::Eraro(e)
    }
}

/// Atajo para crear un error.
fn eraro(linio: usize, mesaĝo: impl Into<String>) -> Eraro {
    Eraro { linio, mesaĝo: mesaĝo.into() }
}

pub struct Interpretilo<W: Write> {
    /// Pila de ámbitos. `medioj[0]` es el global y nunca se saca.
    medioj: Vec<HashMap<String, Variablo>>,
    /// Funciones definidas, por nombre.
    funkcioj: HashMap<String, Rc<Difino>>,
    /// Adonde imprime `presu`. En el programa real es la consola;
    /// en los tests es un `Vec<u8>` para poder revisar lo impreso.
    eligo: W,
    /// Cuántas llamadas a función hay abiertas ahora mismo.
    profundo: usize,
    /// Límite de llamadas anidadas, para cortar una recursión infinita
    /// con un error claro en vez de que el programa explote.
    pub maks_profundo: usize,
}

impl<W: Write> Interpretilo<W> {
    /// Crea un intérprete vacío que imprime en `eligo`.
    pub fn nova(eligo: W) -> Self {
        Interpretilo {
            medioj: vec![HashMap::new()],
            funkcioj: HashMap::new(),
            eligo,
            profundo: 0,
            maks_profundo: 10_000,
        }
    }

    /// Devuelve la salida (útil en los tests para leer lo impreso).
    pub fn eligo(self) -> W {
        self.eligo
    }

    /// Ejecuta un programa completo.
    ///
    /// Antes de ejecutar, registra todas las funciones del nivel superior.
    /// Así se puede llamar a una función que está definida más abajo en el archivo.
    /// "ruli" significa "hacer correr, ejecutar".
    pub fn ruli(&mut self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        let mut viditaj = HashSet::new();
        for o in ordonoj {
            if let Ordono::Funkcio { nomo, linio, .. } = o {
                if !viditaj.insert(nomo.clone()) {
                    // "jam difinita" = "ya definida"
                    return Err(eraro(*linio, format!("Funkcio '{nomo}' jam estas difinita")));
                }
                self.difini(o);
            }
        }

        for o in ordonoj {
            match self.plenumi(o) {
                Ok(()) => {}
                Err(Interrompo::Eraro(e)) => return Err(e),
                // El parser ya impide `redonu` fuera de funciones; esto es solo por seguridad.
                Err(Interrompo::Redono(_, linio)) => {
                    return Err(eraro(linio, "'redonu' nur eblas ene de funkcio"))
                }
            }
        }
        Ok(())
    }

    /// Guarda (o reemplaza) la definición de una función.
    fn difini(&mut self, o: &Ordono) {
        if let Ordono::Funkcio { nomo, parametroj, korpo, redonas, .. } = o {
            let difino = Difino {
                nomo: nomo.clone(),
                parametroj: parametroj.clone(),
                korpo: korpo.clone(),
                redonas: *redonas,
            };
            self.funkcioj.insert(nomo.clone(), Rc::new(difino));
        }
    }

    // ---------- Instrucciones ----------

    /// Ejecuta una instrucción.
    fn plenumi(&mut self, o: &Ordono) -> Result<(), Interrompo> {
        match o {
            Ordono::Estu { nomo, tipo, esprimo, linio } => {
                let valoro = self.taksi(esprimo)?;
                let valoro = match tipo {
                    Some(t) => kontroli_tipon(valoro, *t, *linio, &format!("La variablo '{nomo}'"))?,
                    None => valoro,
                };
                // Se crea en el ámbito actual. Si ya existía una con el mismo
                // nombre en este ámbito, la nueva la reemplaza (como en Rust).
                self.medioj
                    .last_mut()
                    .expect("ĉiam estas almenaŭ unu medio")
                    .insert(nomo.clone(), Variablo { valoro, tipo: *tipo });
            }

            Ordono::Asigno { nomo, esprimo, linio } => {
                let valoro = self.taksi(esprimo)?;
                let Some(variablo) = self.trovi_variablon(nomo) else {
                    // "Nedeklarita" = "No declarada"; "Uzu 'estu' por krei ĝin" = "Usá 'estu' para crearla"
                    return Err(eraro(*linio, format!("Nedeklarita variablo '{nomo}'. Uzu 'estu' por krei ĝin")).into());
                };
                variablo.valoro = match variablo.tipo {
                    Some(t) => kontroli_tipon(valoro, t, *linio, &format!("La variablo '{nomo}'"))?,
                    None => valoro,
                };
            }

            Ordono::Presu { esprimo, linio } => {
                let valoro = self.taksi(esprimo)?;
                writeln!(self.eligo, "{valoro}")
                    .map_err(|e| eraro(*linio, format!("Ne eblis presi: {e}")))?;
            }

            Ordono::EsprimoOrdono { esprimo, .. } => {
                self.taksi(esprimo)?;
            }

            Ordono::Se { kondiĉo, tiam, alie, linio } => {
                if self.kondiĉo(kondiĉo, *linio)? {
                    self.bloko(tiam)?;
                } else if let Some(alie) = alie {
                    self.bloko(alie)?;
                }
            }

            Ordono::Dum { kondiĉo, korpo, linio } => {
                while self.kondiĉo(kondiĉo, *linio)? {
                    self.bloko(korpo)?;
                }
            }

            Ordono::Redonu { esprimo, linio } => {
                let valoro = match esprimo {
                    Some(e) => self.taksi(e)?,
                    None => Valoro::Nenio,
                };
                return Err(Interrompo::Redono(valoro, *linio));
            }

            // Una función definida dentro de un bloco se registra al ejecutarse.
            // (Las del nivel superior ya se registraron en `ruli`.)
            Ordono::Funkcio { .. } => self.difini(o),
        }
        Ok(())
    }

    /// Ejecuta un bloque en un ámbito nuevo, y saca ese ámbito al terminar,
    /// INCLUSO si hubo un error o un `redonu` en el medio.
    fn bloko(&mut self, ordonoj: &[Ordono]) -> Result<(), Interrompo> {
        self.medioj.push(HashMap::new());
        let mut rezulto = Ok(());
        for o in ordonoj {
            rezulto = self.plenumi(o);
            if rezulto.is_err() {
                break;
            }
        }
        self.medioj.pop();
        rezulto
    }

    /// Evalúa la condición de un `se` o `dum`. Tiene que ser `bulea`:
    /// gdm no adivina que 0 o "" significan falso.
    fn kondiĉo(&mut self, e: &Esprimo, linio: usize) -> Result<bool, Eraro> {
        match self.taksi(e)? {
            Valoro::Bulea(b) => Ok(b),
            alia => Err(eraro(
                linio,
                // "La kondiĉo devas esti bulea" = "La condición tiene que ser booleana"
                format!("La kondiĉo devas esti bulea (vera aŭ malvera), sed ĝi estas {}", alia.tipo_nomo()),
            )),
        }
    }

    /// Busca una variable desde el ámbito más interno hacia el global.
    fn trovi_variablon(&mut self, nomo: &str) -> Option<&mut Variablo> {
        self.medioj.iter_mut().rev().find_map(|m| m.get_mut(nomo))
    }

    // ---------- Expresiones ----------

    /// Calcula el valor de una expresión.
    pub fn taksi(&mut self, e: &Esprimo) -> Result<Valoro, Eraro> {
        match e {
            Esprimo::Entjero(n) => Ok(Valoro::Entjero(*n)),
            Esprimo::Reelo(r) => Ok(Valoro::Reelo(*r)),
            Esprimo::Teksto(s) => Ok(Valoro::Teksto(s.clone())),
            Esprimo::Bulea(b) => Ok(Valoro::Bulea(*b)),
            Esprimo::Nenio => Ok(Valoro::Nenio),

            Esprimo::Variablo { nomo, linio } => {
                if let Some(v) = self.trovi_variablon(nomo) {
                    return Ok(v.valoro.clone());
                }
                if self.funkcioj.contains_key(nomo) {
                    // "estas funkcio; voku ĝin" = "es una función; llamala"
                    return Err(eraro(*linio, format!("'{nomo}' estas funkcio; voku ĝin per '{nomo}(...)'")));
                }
                Err(eraro(*linio, format!("Nedeklarita variablo '{nomo}'")))
            }

            Esprimo::Unara { op, dekstra, linio } => {
                let v = self.taksi(dekstra)?;
                match (op, v) {
                    (Operatoro::Ne, Valoro::Bulea(b)) => Ok(Valoro::Bulea(!b)),
                    (Operatoro::Negativo, Valoro::Entjero(n)) => n
                        .checked_neg()
                        .map(Valoro::Entjero)
                        .ok_or_else(|| eraro(*linio, "Entjera superfluo")),
                    (Operatoro::Negativo, Valoro::Reelo(r)) => Ok(Valoro::Reelo(-r)),
                    (op, v) => Err(eraro(
                        *linio,
                        // "Ne eblas apliki X al Y" = "No se puede aplicar X a Y"
                        format!("Ne eblas apliki '{}' al {}", op.simbolo(), v.tipo_nomo()),
                    )),
                }
            }

            // `kaj` y `aŭ` son de "cortocircuito": si con el lado izquierdo ya
            // se sabe el resultado, el derecho NO se evalúa.
            // Ej.: `ne_nulo kaj 10 / x > 1` no divide si `ne_nulo` es malvera.
            Esprimo::Binara { op: op @ (Operatoro::Kaj | Operatoro::Au), maldekstra, dekstra, linio } => {
                let m = self.bulea_operando(maldekstra, *op, *linio)?;
                match (op, m) {
                    (Operatoro::Kaj, false) => Ok(Valoro::Bulea(false)),
                    (Operatoro::Au, true) => Ok(Valoro::Bulea(true)),
                    _ => Ok(Valoro::Bulea(self.bulea_operando(dekstra, *op, *linio)?)),
                }
            }

            Esprimo::Binara { op, maldekstra, dekstra, linio } => {
                let m = self.taksi(maldekstra)?;
                let d = self.taksi(dekstra)?;
                binara_operacio(*op, m, d, *linio)
            }

            Esprimo::Alvoko { nomo, argumentoj, linio } => self.alvoki(nomo, argumentoj, *linio),
        }
    }

    /// Evalúa un operando de `kaj`/`aŭ` y exige que sea bulea.
    fn bulea_operando(&mut self, e: &Esprimo, op: Operatoro, linio: usize) -> Result<bool, Eraro> {
        match self.taksi(e)? {
            Valoro::Bulea(b) => Ok(b),
            alia => Err(eraro(
                linio,
                format!("'{}' bezonas bulean valoron, sed ricevis valoron de tipo {}", op.simbolo(), alia.tipo_nomo()),
            )),
        }
    }

    /// Llama a una función del usuario.
    ///
    /// Pasos:
    /// 1. Buscar la función y chequear la cantidad de argumentos.
    /// 2. Evaluar los argumentos (en el ámbito de quien llama) y chequear sus tipos.
    /// 3. Dejar visibles SOLO las variables globales y los parámetros:
    ///    la función no ve las variables locales de quien la llamó.
    /// 4. Ejecutar el cuerpo hasta un `redonu` o hasta el final.
    /// 5. Restaurar los ámbitos de quien llamó, pase lo que pase.
    /// 6. Chequear el valor devuelto contra el tipo de retorno declarado.
    fn alvoki(&mut self, nomo: &str, argumentoj: &[Esprimo], linio: usize) -> Result<Valoro, Eraro> {
        // 1.
        let Some(difino) = self.funkcioj.get(nomo).cloned() else {
            return Err(eraro(linio, format!("Nekonata funkcio '{nomo}'")));
        };
        if argumentoj.len() != difino.parametroj.len() {
            return Err(eraro(
                linio,
                // Esperanto: 1 argumenton (singular), 2 argumentojn (plural).
                format!(
                    "Funkcio '{nomo}' atendas {} {}, sed ricevis {}",
                    difino.parametroj.len(),
                    if difino.parametroj.len() == 1 { "argumenton" } else { "argumentojn" },
                    argumentoj.len()
                ),
            ));
        }

        // 2.
        let mut lokaj = HashMap::new();
        for (argumento, parametro) in argumentoj.iter().zip(&difino.parametroj) {
            let valoro = self.taksi(argumento)?;
            let valoro = kontroli_tipon(
                valoro,
                parametro.tipo,
                linio,
                &format!("La parametro '{}' de '{nomo}'", parametro.nomo),
            )?;
            lokaj.insert(parametro.nomo.clone(), Variablo { valoro, tipo: Some(parametro.tipo) });
        }

        if self.profundo >= self.maks_profundo {
            // "Tro profunda rekursio" = "Recursión demasiado profunda"
            return Err(eraro(
                linio,
                format!("Tro profunda rekursio: pli ol {} alvokoj ene de aliaj", self.maks_profundo),
            ));
        }

        // 3.
        self.profundo += 1;
        let ekstera = self.medioj.split_off(1); // todo menos el global
        self.medioj.push(lokaj);

        // 4.
        let mut redono = None;
        let mut eraro_en_korpo = None;
        for o in &difino.korpo {
            match self.plenumi(o) {
                Ok(()) => {}
                Err(Interrompo::Redono(v, l)) => {
                    redono = Some((v, l));
                    break;
                }
                Err(Interrompo::Eraro(e)) => {
                    eraro_en_korpo = Some(e);
                    break;
                }
            }
        }

        // 5.
        self.medioj.truncate(1);
        self.medioj.extend(ekstera);
        self.profundo -= 1;

        if let Some(e) = eraro_en_korpo {
            return Err(e);
        }

        // 6.
        match (redono, difino.redonas) {
            (Some((v, l)), Some(t)) => {
                kontroli_tipon(v, t, l, &format!("La redonata valoro de '{}'", difino.nomo))
            }
            (Some((v, _)), None) => Ok(v),
            (None, Some(t)) => Err(eraro(
                linio,
                format!("Funkcio '{}' devas redoni valoron de tipo {}, sed finiĝis sen 'redonu'", difino.nomo, t.nomo()),
            )),
            (None, None) => Ok(Valoro::Nenio),
        }
    }
}

/// Chequea (y si hace falta convierte) un valor contra un tipo declarado.
/// `kio` describe qué se está chequeando, para el mensaje de error.
/// "kontroli tipon" = "controlar el tipo"; "kio" = "qué".
fn kontroli_tipon(valoro: Valoro, tipo: Tipo, linio: usize, kio: &str) -> Result<Valoro, Eraro> {
    let tipo_nomo = valoro.tipo_nomo();
    valoro
        .konverti_al(tipo)
        .ok_or_else(|| eraro(linio, format!("{kio} devas esti de tipo {}, sed ricevis valoron de tipo {tipo_nomo}", tipo.nomo())))
}

/// Aplica un operador binario (excepto `kaj`/`aŭ`, que se tratan aparte).
fn binara_operacio(op: Operatoro, m: Valoro, d: Valoro, linio: usize) -> Result<Valoro, Eraro> {
    use Operatoro::*;
    use Valoro::*;

    match (op, &m, &d) {
        // `+` con texto concatena; el otro lado se convierte a texto.
        // "Aĝo: " + 30 → "Aĝo: 30"
        (Aldono, Teksto(a), _) => Ok(Teksto(format!("{a}{d}"))),
        (Aldono, _, Teksto(b)) => Ok(Teksto(format!("{m}{b}"))),

        (Egaleco, _, _) => Ok(Bulea(egalas(&m, &d))),
        (NeEgaleco, _, _) => Ok(Bulea(!egalas(&m, &d))),

        // Aritmética entre enteros: el resultado es entero (7 / 2 = 3).
        (Aldono | Subtraho | Multipliko | Divido | Modulo, Entjero(a), Entjero(b)) => {
            entjera_operacio(op, *a, *b, linio)
        }
        // Si hay al menos un real, el resultado es real (7 / 2.0 = 3.5).
        (Aldono | Subtraho | Multipliko | Divido | Modulo, _, _)
            if m.kiel_nombro().is_some() && d.kiel_nombro().is_some() =>
        {
            reela_operacio(op, m.kiel_nombro().unwrap(), d.kiel_nombro().unwrap(), linio)
        }

        // Comparaciones.
        (MalpliOl | MalpliOlEgaleco | PliOl | PliOlEgaleco, Entjero(a), Entjero(b)) => Ok(Bulea(kompari(op, a, b))),
        (MalpliOl | MalpliOlEgaleco | PliOl | PliOlEgaleco, Teksto(a), Teksto(b)) => Ok(Bulea(kompari(op, a, b))),
        (MalpliOl | MalpliOlEgaleco | PliOl | PliOlEgaleco, _, _)
            if m.kiel_nombro().is_some() && d.kiel_nombro().is_some() =>
        {
            Ok(Bulea(kompari(op, &m.kiel_nombro().unwrap(), &d.kiel_nombro().unwrap())))
        }

        _ => Err(eraro(
            linio,
            format!("Ne eblas apliki '{}' al {} kaj {}", op.simbolo(), m.tipo_nomo(), d.tipo_nomo()),
        )),
    }
}

/// Igualdad: los números se comparan por valor aunque uno sea entero y
/// el otro real (2 == 2.0 es vera); otros tipos distintos nunca son iguales.
fn egalas(m: &Valoro, d: &Valoro) -> bool {
    match (m.kiel_nombro(), d.kiel_nombro()) {
        (Some(a), Some(b)) => a == b,
        _ => m == d,
    }
}

fn kompari<T: PartialOrd>(op: Operatoro, a: &T, b: &T) -> bool {
    match op {
        Operatoro::MalpliOl => a < b,
        Operatoro::MalpliOlEgaleco => a <= b,
        Operatoro::PliOl => a > b,
        Operatoro::PliOlEgaleco => a >= b,
        _ => unreachable!("kompari nur por komparaj operatoroj"),
    }
}

/// Aritmética entera con control de desborde y de división por cero.
fn entjera_operacio(op: Operatoro, a: i64, b: i64, linio: usize) -> Result<Valoro, Eraro> {
    if b == 0 && matches!(op, Operatoro::Divido | Operatoro::Modulo) {
        // "Divido per nulo" = "División por cero"
        return Err(eraro(linio, "Divido per nulo"));
    }
    let rezulto = match op {
        Operatoro::Aldono => a.checked_add(b),
        Operatoro::Subtraho => a.checked_sub(b),
        Operatoro::Multipliko => a.checked_mul(b),
        Operatoro::Divido => a.checked_div(b),
        Operatoro::Modulo => a.checked_rem(b),
        _ => unreachable!(),
    };
    // "superfluo" = "desborde": el resultado no entra en un i64.
    rezulto
        .map(Valoro::Entjero)
        .ok_or_else(|| eraro(linio, "Entjera superfluo: la rezulto estas tro granda"))
}

/// Aritmética real. También rechaza dividir por cero, para ser coherente con los enteros.
fn reela_operacio(op: Operatoro, a: f64, b: f64, linio: usize) -> Result<Valoro, Eraro> {
    if b == 0.0 && matches!(op, Operatoro::Divido | Operatoro::Modulo) {
        return Err(eraro(linio, "Divido per nulo"));
    }
    let r = match op {
        Operatoro::Aldono => a + b,
        Operatoro::Subtraho => a - b,
        Operatoro::Multipliko => a * b,
        Operatoro::Divido => a / b,
        Operatoro::Modulo => a % b,
        _ => unreachable!(),
    };
    Ok(Valoro::Reelo(r))
}

// ---------- Pruebas / Testoj ----------

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::lexer::Leksilo;
    use crate::parser::Sintaksanalizilo;

    /// Ejecuta un programa y devuelve lo que imprimió, o el primer error.
    fn ruli(fonto: &str) -> Result<String, Eraro> {
        let tokenoj = Leksilo::nova(fonto).skani().expect("leksikaj eraroj");
        let ordonoj = Sintaksanalizilo::nova(tokenoj).analizi().expect("sintaksaj eraroj");
        let mut i = Interpretilo::nova(Vec::new());
        i.ruli(&ordonoj)?;
        Ok(String::from_utf8(i.eligo()).unwrap())
    }

    /// Ejecuta y devuelve solo el mensaje de error.
    fn eraro_de(fonto: &str) -> String {
        ruli(fonto).unwrap_err().mesaĝo
    }

    #[test]
    fn saluton_mondo() {
        assert_eq!(ruli(r#"presu "Saluton, mondo!";"#).unwrap(), "Saluton, mondo!\n");
    }

    #[test]
    fn aritmetiko() {
        assert_eq!(ruli("presu 1 + 2 * 3;").unwrap(), "7\n");
        assert_eq!(ruli("presu (1 + 2) * 3;").unwrap(), "9\n");
        assert_eq!(ruli("presu 7 / 2;").unwrap(), "3\n");
        assert_eq!(ruli("presu 7 / 2.0;").unwrap(), "3.5\n");
        assert_eq!(ruli("presu 7 % 3;").unwrap(), "1\n");
        assert_eq!(ruli("presu -2 * 3;").unwrap(), "-6\n");
        assert_eq!(ruli("presu 2.0;").unwrap(), "2.0\n");
    }

    #[test]
    fn tekstoj() {
        assert_eq!(ruli(r#"presu "a" + "b";"#).unwrap(), "ab\n");
        assert_eq!(ruli(r#"presu "Aĝo: " + 30;"#).unwrap(), "Aĝo: 30\n");
        assert_eq!(ruli(r#"presu 1 + 2 + " pomoj";"#).unwrap(), "3 pomoj\n");
        assert_eq!(ruli(r#"presu "abc" < "abd";"#).unwrap(), "vera\n");
    }

    #[test]
    fn logiko_kaj_komparoj() {
        assert_eq!(ruli("presu 3 > 2 kaj ne (1 == 2);").unwrap(), "vera\n");
        assert_eq!(ruli("presu 2 == 2.0;").unwrap(), "vera\n");
        assert_eq!(ruli(r#"presu 1 == "1";"#).unwrap(), "malvera\n");
        assert_eq!(ruli("presu nenio == nenio;").unwrap(), "vera\n");
    }

    /// `kaj` no evalúa el lado derecho si el izquierdo ya es malvera.
    #[test]
    fn mallonga_cirkvito() {
        assert_eq!(ruli("estu x = 0;\npresu x != 0 kaj 10 / x > 1;").unwrap(), "malvera\n");
        assert_eq!(ruli("estu x = 0;\npresu x == 0 aŭ 10 / x > 1;").unwrap(), "vera\n");
    }

    #[test]
    fn variabloj_kaj_asigno() {
        assert_eq!(ruli("estu a = 1;\na = a + 41;\npresu a;").unwrap(), "42\n");
    }

    #[test]
    fn se_alie() {
        let p = r#"
            estu aĝo = 15;
            se aĝo >= 18 { presu "plenaĝa"; }
            alie se aĝo > 12 { presu "adoleskanto"; }
            alie { presu "infano"; }
        "#;
        assert_eq!(ruli(p).unwrap(), "adoleskanto\n");
    }

    #[test]
    fn dum_ciklo() {
        let p = "estu i = 0;\ndum i < 3 { presu i; i = i + 1; }";
        assert_eq!(ruli(p).unwrap(), "0\n1\n2\n");
    }

    /// Una variable creada dentro de un bloque no existe afuera.
    #[test]
    fn amplekso_de_bloko() {
        assert_eq!(
            eraro_de("se vera { estu interna = 1; }\npresu interna;"),
            "Nedeklarita variablo 'interna'"
        );
        // Pero sí se puede MODIFICAR una variable de afuera desde adentro.
        assert_eq!(ruli("estu a = 1;\nse vera { a = 2; }\npresu a;").unwrap(), "2\n");
    }

    #[test]
    fn funkcioj_kaj_rekursio() {
        let p = r#"
            funkcio faktorialo(n: entjero): entjero {
                se n <= 1 { redonu 1; }
                redonu n * faktorialo(n - 1);
            }
            presu faktorialo(10);
        "#;
        assert_eq!(ruli(p).unwrap(), "3628800\n");
    }

    /// Se puede llamar a una función definida más abajo.
    #[test]
    fn funkcio_difinita_poste() {
        assert_eq!(ruli("presu duobla(21);\nfunkcio duobla(x: entjero) { redonu x * 2; }").unwrap(), "42\n");
    }

    /// `redonu` dentro de un `dum` sale de la función entera.
    #[test]
    fn redonu_el_ciklo() {
        let p = r#"
            funkcio unua_pli_granda_ol(limo: entjero): entjero {
                estu i = 0;
                dum vera {
                    se i * i > limo { redonu i; }
                    i = i + 1;
                }
            }
            presu unua_pli_granda_ol(50);
        "#;
        assert_eq!(ruli(p).unwrap(), "8\n");
    }

    /// Una función sin tipo de retorno y sin `redonu` devuelve nenio.
    #[test]
    fn funkcio_sen_redono() {
        let p = r#"funkcio saluti(nomo: teksto) { presu "Saluton, " + nomo + "!"; }
                   estu r = saluti("Diego");
                   presu r;"#;
        assert_eq!(ruli(p).unwrap(), "Saluton, Diego!\nnenio\n");
    }

    /// La función solo ve las variables globales y sus parámetros,
    /// no las locales de quien la llamó.
    #[test]
    fn funkcio_ne_vidas_lokajn_de_alvokanto() {
        let p = r#"
            estu globala = 10;
            funkcio f(): entjero { redonu globala; }
            funkcio g(): entjero { estu loka = 5; redonu h(); }
            funkcio h(): entjero { redonu loka; }
            presu f();
            presu g();
        "#;
        assert_eq!(eraro_de(p), "Nedeklarita variablo 'loka'");
    }

    /// Después de un error dentro de una función, los ámbitos quedan bien.
    #[test]
    fn medioj_restariĝas_post_alvoko() {
        let p = r#"
            funkcio f(x: entjero): entjero { estu y = x; redonu y; }
            estu a = 1;
            se vera { estu b = 2; presu f(b) + b; }
            presu a;
        "#;
        assert_eq!(ruli(p).unwrap(), "4\n1\n");
    }

    // ---------- Tipos ----------

    #[test]
    fn tipoj_kontrolitaj() {
        assert_eq!(
            eraro_de(r#"estu a: entjero = "teksto";"#),
            "La variablo 'a' devas esti de tipo entjero, sed ricevis valoron de tipo teksto"
        );
        assert_eq!(
            eraro_de("estu a: entjero = 1;\na = 2.5;"),
            "La variablo 'a' devas esti de tipo entjero, sed ricevis valoron de tipo reelo"
        );
        // Un entjero se acepta donde se espera un reelo.
        assert_eq!(ruli("estu r: reelo = 5;\npresu r;").unwrap(), "5.0\n");
    }

    #[test]
    fn parametroj_kaj_redono_kontrolitaj() {
        assert_eq!(
            eraro_de(r#"funkcio f(n: entjero) { }  f("x");"#),
            "La parametro 'n' de 'f' devas esti de tipo entjero, sed ricevis valoron de tipo teksto"
        );
        assert_eq!(
            eraro_de(r#"funkcio f(): entjero { redonu "x"; }  f();"#),
            "La redonata valoro de 'f' devas esti de tipo entjero, sed ricevis valoron de tipo teksto"
        );
        assert_eq!(
            eraro_de("funkcio f(): entjero { }  f();"),
            "Funkcio 'f' devas redoni valoron de tipo entjero, sed finiĝis sen 'redonu'"
        );
    }

    // ---------- Errores en tiempo de ejecución ----------

    #[test]
    fn rultempaj_eraroj() {
        assert_eq!(eraro_de("presu 1 / 0;"), "Divido per nulo");
        assert_eq!(eraro_de("presu 1.0 % 0;"), "Divido per nulo");
        assert_eq!(eraro_de("presu 9223372036854775807 + 1;"), "Entjera superfluo: la rezulto estas tro granda");
        assert_eq!(eraro_de("x = 1;"), "Nedeklarita variablo 'x'. Uzu 'estu' por krei ĝin");
        assert_eq!(eraro_de("presu nekonata(1);"), "Nekonata funkcio 'nekonata'");
        assert_eq!(eraro_de(r#"presu ne "a";"#), "Ne eblas apliki 'ne' al teksto");
        assert_eq!(eraro_de(r#"presu "a" * 2;"#), "Ne eblas apliki '*' al teksto kaj entjero");
        assert_eq!(eraro_de("presu 1 kaj vera;"), "'kaj' bezonas bulean valoron, sed ricevis valoron de tipo entjero");
        assert_eq!(
            eraro_de("se 1 { }"),
            "La kondiĉo devas esti bulea (vera aŭ malvera), sed ĝi estas entjero"
        );
        assert_eq!(
            eraro_de("funkcio f(a: entjero) { }  f();"),
            "Funkcio 'f' atendas 1 argumenton, sed ricevis 0"
        );
        assert_eq!(
            eraro_de("funkcio f() { }  presu f;"),
            "'f' estas funkcio; voku ĝin per 'f(...)'"
        );
        assert_eq!(
            eraro_de("funkcio f() { }\nfunkcio f() { }"),
            "Funkcio 'f' jam estas difinita"
        );
    }

    #[test]
    fn eraroj_havas_ĝustan_linion() {
        let e = ruli("estu a = 1;\n\npresu a / 0;").unwrap_err();
        assert_eq!(e.linio, 3);
    }

    #[test]
    fn senfina_rekursio() {
        let tokenoj = Leksilo::nova("funkcio f() { f(); }\nf();").skani().unwrap();
        let ordonoj = Sintaksanalizilo::nova(tokenoj).analizi().unwrap();
        let mut i = Interpretilo::nova(Vec::new());
        i.maks_profundo = 50; // bajo, para que el test no dependa del tamaño de la pila
        assert_eq!(
            i.ruli(&ordonoj).unwrap_err().mesaĝo,
            "Tro profunda rekursio: pli ol 50 alvokoj ene de aliaj"
        );
    }
}
