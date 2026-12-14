// interpretilo.rs — Interpretilo: el intérprete. Recorre el AST y lo ejecuta.
//
// Idea general:
//   - `plenumi` ejecuta una instrucción (Ordono).
//   - `taksi` calcula el valor de una expresión (Esprimo).
//   - Las variables viven en una pila de "medioj" (ámbitos): cada bloque
//     `{ }` agrega uno al entrar y lo saca al salir. Así una variable creada
//     dentro de un `se` desaparece al terminar el `se`.
//   - Las funciones, clases e interfaces se guardan aparte, por nombre.
//   - Dentro de un método, `mem` indica el objeto actual y en qué clase está
//     escrito el método (para resolver `patro`).
//
// Glosario breve:
// - interpretilo = intérprete
// - plenumi = ejecutar, cumplir
// - taksi = evaluar, estimar
// - medio/medioj = entorno/entornos (ámbitos de variables)
// - alvoko / voki = llamada / llamar
// - redono = devolución (de redoni = devolver)
// - eligo = salida (adonde se imprime)
// - profundo = profundidad
// - kunteksto = contexto
// - registri = registrar

use crate::ast::*;
use crate::eraro::Eraro;
use crate::kolektoj;
use crate::valoro::{ElektoValoro, Klaso, Objekto, Sekvenco, Valoro, VortaroDatumoj};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::rc::Rc;

/// Una variable guardada: su valor actual y, si se declaró, su tipo.
/// Si tiene tipo, toda asignación nueva se chequea contra él.
struct Variablo {
    valoro: Valoro,
    tipo: Option<Tipo>,
}

/// Qué es `mem` mientras corre un método.
/// - `objekto`: el objeto sobre el que se llamó el método.
/// - `klaso`: la clase donde está ESCRITO el método. No siempre es la clase
///   del objeto: si `Hundo` hereda `priskribi()` de `Besto`, dentro de
///   `priskribi` la clase es `Besto`, y `patro` se refiere al padre de `Besto`.
#[derive(Clone)]
struct MemKunteksto {
    objekto: Rc<RefCell<Objekto>>,
    klaso: Rc<Klaso>,
}

/// Motivos por los que se interrumpe la ejecución normal de instrucciones.
///
/// `redonu` no es un error, pero tiene que "saltar" hacia afuera atravesando
/// todos los `se` y `dum` hasta llegar a la función. Lo mismo `haltu` y
/// `daŭrigu`, que saltan hasta el ciclo más cercano. Usar el mismo canal que
/// los errores (`Err`) permite hacerlo con el operador `?`.
/// "interrompo" significa "interrupción".
enum Interrompo {
    Eraro(Eraro),
    Redono(Valoro, usize),
    /// `haltu;`: salir del ciclo.
    Haltu,
    /// `daŭrigu;`: pasar a la próxima vuelta.
    Daŭrigu,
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
    funkcioj: HashMap<String, Rc<Metodo>>,
    /// Clases registradas, por nombre.
    klasoj: HashMap<String, Rc<Klaso>>,
    /// Interfaces registradas, por nombre.
    interfacoj: HashMap<String, Rc<InterfacoDifino>>,
    /// Enums (`elekto`) registrados, por nombre.
    elektoj: HashMap<String, Rc<ElektoDifino>>,
    /// El objeto actual (`mem`) si estamos dentro de un método.
    mem: Option<MemKunteksto>,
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
            klasoj: HashMap::new(),
            interfacoj: HashMap::new(),
            elektoj: HashMap::new(),
            mem: None,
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
    /// Antes de ejecutar la primera línea:
    /// 1. Registra interfaces, clases y funciones. Así se pueden usar aunque
    ///    estén definidas más abajo en el archivo.
    /// 2. Verifica que existan todas las clases e interfaces usadas como tipo.
    ///    Así un error de nombre aparece enseguida, no a mitad del programa.
    /// "ruli" significa "hacer correr, ejecutar".
    pub fn ruli(&mut self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        self.registri_elektojn(ordonoj)?;
        self.registri_interfacojn(ordonoj)?;
        self.registri_klasojn(ordonoj)?;

        let mut viditaj = HashSet::new();
        for o in ordonoj {
            if let Ordono::Funkcio { nomo, linio, .. } = o {
                if !viditaj.insert(nomo.clone()) {
                    // "jam difinita" = "ya definida"
                    return Err(eraro(*linio, format!("Funkcio '{nomo}' jam estas difinita")));
                }
                self.difini_funkcion(o);
            }
        }

        self.kontroli_tipojn(ordonoj)?;

        for o in ordonoj {
            match self.plenumi(o) {
                Ok(()) => {}
                Err(Interrompo::Eraro(e)) => return Err(e),
                // El parser ya impide `redonu` fuera de funciones; esto es solo por seguridad.
                Err(Interrompo::Redono(_, linio)) => {
                    return Err(eraro(linio, "'redonu' nur eblas ene de funkcio"))
                }
                Err(Interrompo::Haltu | Interrompo::Daŭrigu) => {
                    return Err(eraro(0, "'haltu' kaj 'daŭrigu' nur eblas ene de ciklo"))
                }
            }
        }
        Ok(())
    }

    /// Guarda (o reemplaza) la definición de una función.
    fn difini_funkcion(&mut self, o: &Ordono) {
        if let Ordono::Funkcio { nomo, parametroj, korpo, redonas, linio } = o {
            let metodo = Metodo {
                nomo: nomo.clone(),
                parametroj: parametroj.clone(),
                korpo: korpo.clone(),
                redonas: redonas.clone(),
                linio: *linio,
            };
            self.funkcioj.insert(nomo.clone(), Rc::new(metodo));
        }
    }

    // ---------- Registro de interfaces y clases ----------

    fn registri_elektojn(&mut self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        let mut viditaj = HashSet::new();
        for o in ordonoj {
            let Ordono::Elekto(e) = o else { continue };
            if !viditaj.insert(e.nomo.as_str()) {
                return Err(eraro(e.linio, format!("Elekto '{}' jam estas difinita", e.nomo)));
            }
            let mut variantoj = HashSet::new();
            for v in &e.variantoj {
                if !variantoj.insert(v.nomo.as_str()) {
                    return Err(eraro(v.linio, format!("La elekto '{}' jam havas varianton '{}'", e.nomo, v.nomo)));
                }
            }
            self.elektoj.insert(e.nomo.clone(), Rc::new(e.clone()));
        }
        Ok(())
    }

    fn registri_interfacojn(&mut self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        let mut viditaj = HashSet::new();
        for o in ordonoj {
            let Ordono::Interfaco(i) = o else { continue };
            if !viditaj.insert(i.nomo.as_str()) {
                return Err(eraro(i.linio, format!("Interfaco '{}' jam estas difinita", i.nomo)));
            }
            let mut metodoj = HashSet::new();
            for s in &i.metodoj {
                if !metodoj.insert(s.nomo.as_str()) {
                    return Err(eraro(s.linio, format!("La interfaco '{}' jam havas metodon '{}'", i.nomo, s.nomo)));
                }
            }
            self.interfacoj.insert(i.nomo.clone(), Rc::new(i.clone()));
        }
        Ok(())
    }

    /// Registra las clases del programa.
    ///
    /// Una clase hija necesita que su padre ya esté registrado, pero el padre
    /// puede estar escrito más abajo. Por eso se registra en rondas: en cada
    /// ronda entran las clases cuyo padre ya existe. Si en una ronda no puede
    /// entrar ninguna, hay herencia circular (A etendas B, B etendas A).
    fn registri_klasojn(&mut self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        let difinoj: Vec<&KlasoDifino> = ordonoj
            .iter()
            .filter_map(|o| if let Ordono::Klaso(k) = o { Some(k) } else { None })
            .collect();

        let mut viditaj = HashSet::new();
        for k in &difinoj {
            if !viditaj.insert(k.nomo.as_str()) {
                return Err(eraro(k.linio, format!("Klaso '{}' jam estas difinita", k.nomo)));
            }
            if self.interfacoj.contains_key(&k.nomo) {
                return Err(eraro(k.linio, format!("'{}' jam estas nomo de interfaco", k.nomo)));
            }
            if self.elektoj.contains_key(&k.nomo) {
                return Err(eraro(k.linio, format!("'{}' jam estas nomo de elekto", k.nomo)));
            }
        }

        let mut atendantaj = difinoj; // "atendantaj" = "las que esperan"
        while !atendantaj.is_empty() {
            let nomoj: HashSet<&str> = atendantaj.iter().map(|k| k.nomo.as_str()).collect();
            let (pretaj, ne_pretaj): (Vec<&KlasoDifino>, Vec<&KlasoDifino>) = atendantaj
                .into_iter()
                .partition(|k| k.patro.as_deref().map_or(true, |p| !nomoj.contains(p)));
            if pretaj.is_empty() {
                let k = ne_pretaj[0];
                return Err(eraro(
                    k.linio,
                    format!("Cikla heredado: la klaso '{}' heredas (nerekte) de si mem", k.nomo),
                ));
            }
            for k in pretaj {
                self.registri_klason(k)?;
            }
            atendantaj = ne_pretaj;
        }
        Ok(())
    }

    /// Registra una clase: resuelve su padre, controla sus miembros y
    /// verifica que cumpla todas las interfaces que dice realizar.
    fn registri_klason(&mut self, k: &KlasoDifino) -> Result<(), Eraro> {
        let patro = match &k.patro {
            None => None,
            Some(p) => match self.klasoj.get(p) {
                Some(pk) => Some(pk.clone()),
                None if self.interfacoj.contains_key(p) => {
                    return Err(eraro(
                        k.linio,
                        format!("'{p}' estas interfaco; por interfacoj uzu 'realigas', ne 'etendas'"),
                    ))
                }
                None => return Err(eraro(k.linio, format!("Nekonata patra klaso '{p}'"))),
            },
        };

        for i in &k.interfacoj {
            if !self.interfacoj.contains_key(i) {
                let mesaĝo = if self.klasoj.contains_key(i) {
                    format!("'{i}' estas klaso; por klasoj uzu 'etendas', ne 'realigas'")
                } else {
                    format!("Nekonata interfaco '{i}'")
                };
                return Err(eraro(k.linio, mesaĝo));
            }
        }

        // Nombres repetidos dentro de la clase, o campos que ya tiene el padre.
        let mut nomoj = HashSet::new();
        for kampo in &k.kampoj {
            if !nomoj.insert(kampo.nomo.as_str()) {
                return Err(eraro(kampo.linio, format!("La klaso '{}' jam havas membron '{}'", k.nomo, kampo.nomo)));
            }
            if let Some(p) = &patro {
                if p.trovi_kampon(&kampo.nomo).is_some() {
                    return Err(eraro(
                        kampo.linio,
                        format!("La kampo '{}' jam ekzistas en la patra klaso '{}'", kampo.nomo, p.nomo),
                    ));
                }
            }
        }
        for m in &k.metodoj {
            if !nomoj.insert(m.nomo.as_str()) {
                return Err(eraro(m.linio, format!("La klaso '{}' jam havas membron '{}'", k.nomo, m.nomo)));
            }
        }

        let klaso = Rc::new(Klaso {
            nomo: k.nomo.clone(),
            patro,
            interfacoj: k.interfacoj.clone(),
            kampoj: k.kampoj.clone(),
            konstruilo: k.konstruilo.clone().map(Rc::new),
            metodoj: k.metodoj.iter().map(|m| (m.nomo.clone(), Rc::new(m.clone()))).collect(),
        });

        // Cada interfaz: la clase (o un padre) tiene que tener cada método,
        // con los mismos parámetros y el mismo tipo de retorno.
        for i_nomo in &k.interfacoj {
            let interfaco = self.interfacoj[i_nomo].clone();
            for s in &interfaco.metodoj {
                let atendita = subskribo_teksto(&s.nomo, &s.parametroj, s.redonas.as_ref());
                match klaso.trovi_metodon(&s.nomo) {
                    None => {
                        return Err(eraro(
                            k.linio,
                            format!("La klaso '{}' realigas '{i_nomo}', sed mankas la metodo '{atendita}'", k.nomo),
                        ))
                    }
                    Some((m, _)) => {
                        let samaj_tipoj = m.parametroj.len() == s.parametroj.len()
                            && m.parametroj.iter().zip(&s.parametroj).all(|(a, b)| a.tipo == b.tipo)
                            && m.redonas == s.redonas;
                        if !samaj_tipoj {
                            let trovita = subskribo_teksto(&m.nomo, &m.parametroj, m.redonas.as_ref());
                            return Err(eraro(
                                m.linio,
                                format!(
                                    "La metodo '{}' de '{}' ne kongruas kun la interfaco '{i_nomo}': atendis '{atendita}', sed trovis '{trovita}'",
                                    m.nomo, k.nomo
                                ),
                            ));
                        }
                    }
                }
            }
        }

        self.klasoj.insert(k.nomo.clone(), klaso);
        Ok(())
    }

    // ---------- Verificación de tipos antes de ejecutar ----------

    /// Recorre todo el programa y verifica que cada clase o interfaz usada
    /// como tipo (en variables, parámetros, retornos y campos) exista.
    fn kontroli_tipojn(&self, ordonoj: &[Ordono]) -> Result<(), Eraro> {
        for o in ordonoj {
            match o {
                Ordono::Estu { tipo: Some(t), linio, .. } => self.tipo_ekzistas(t, *linio)?,
                Ordono::Funkcio { parametroj, redonas, korpo, linio, .. } => {
                    self.kontroli_kapon(parametroj, redonas.as_ref(), *linio)?;
                    self.kontroli_tipojn(korpo)?;
                }
                Ordono::Se { tiam, alie, .. } => {
                    self.kontroli_tipojn(tiam)?;
                    if let Some(a) = alie {
                        self.kontroli_tipojn(a)?;
                    }
                }
                Ordono::Dum { korpo, .. } => self.kontroli_tipojn(korpo)?,
                Ordono::Por { korpo, .. } => self.kontroli_tipojn(korpo)?,
                Ordono::Elekto(e) => {
                    for v in &e.variantoj {
                        for t in &v.kampoj {
                            self.tipo_ekzistas(t, v.linio)?;
                        }
                    }
                }
                Ordono::Kongruu { kazoj, linio, .. } => {
                    self.kontroli_kongruu(kazoj, *linio)?;
                    for k in kazoj {
                        self.kontroli_tipojn(&k.korpo)?;
                    }
                }
                Ordono::Klaso(k) => {
                    for kampo in &k.kampoj {
                        self.tipo_ekzistas(&kampo.tipo, kampo.linio)?;
                    }
                    for m in k.metodoj.iter().chain(k.konstruilo.iter()) {
                        self.kontroli_kapon(&m.parametroj, m.redonas.as_ref(), m.linio)?;
                        self.kontroli_tipojn(&m.korpo)?;
                    }
                }
                Ordono::Interfaco(i) => {
                    for s in &i.metodoj {
                        self.kontroli_kapon(&s.parametroj, s.redonas.as_ref(), s.linio)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn kontroli_kapon(&self, parametroj: &[Parametro], redonas: Option<&Tipo>, linio: usize) -> Result<(), Eraro> {
        for p in parametroj {
            self.tipo_ekzistas(&p.tipo, p.linio)?;
        }
        if let Some(t) = redonas {
            self.tipo_ekzistas(t, linio)?;
        }
        Ok(())
    }

    /// Verifica que un tipo exista, también dentro de `< >`:
    /// en `listo<Besto>`, la clase `Besto` tiene que existir.
    fn tipo_ekzistas(&self, tipo: &Tipo, linio: usize) -> Result<(), Eraro> {
        match tipo {
            Tipo::Objekto(nomo) => {
                if !self.klasoj.contains_key(nomo) && !self.interfacoj.contains_key(nomo) && !self.elektoj.contains_key(nomo) {
                    return Err(eraro(
                        linio,
                        // "Nekonata tipo" = "Tipo desconocido"
                        format!("Nekonata tipo '{nomo}'. Uzu entjero, reelo, teksto, bulea, kolekton, aŭ nomon de klaso, interfaco aŭ elekto"),
                    ));
                }
            }
            Tipo::Listo(Some(t)) | Tipo::Stako(Some(t)) | Tipo::Vico(Some(t)) => self.tipo_ekzistas(t, linio)?,
            Tipo::Aro(Some(t)) => {
                self.tipo_ekzistas(t, linio)?;
                self.ŝlosila_tipo(t, "ero de aro", linio)?;
            }
            Tipo::Vortaro(Some(kv)) => {
                self.tipo_ekzistas(&kv.0, linio)?;
                self.tipo_ekzistas(&kv.1, linio)?;
                self.ŝlosila_tipo(&kv.0, "ŝlosilo de vortaro", linio)?;
            }
            Tipo::Opo(Some(tipoj)) => {
                for t in tipoj {
                    self.tipo_ekzistas(t, linio)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Las claves de un `vortaro` y los elementos de un `aro` tienen que ser
    /// valores que no cambian y se comparan exactamente.
    fn ŝlosila_tipo(&self, tipo: &Tipo, kio: &str, linio: usize) -> Result<(), Eraro> {
        let bona = match tipo {
            Tipo::Entjero | Tipo::Teksto | Tipo::Bulea => true,
            Tipo::Opo(Some(tipoj)) => return tipoj.iter().try_for_each(|t| self.ŝlosila_tipo(t, kio, linio)),
            Tipo::Opo(None) => true,
            Tipo::Objekto(nomo) => self.elektoj.contains_key(nomo),
            _ => false,
        };
        if bona {
            Ok(())
        } else {
            Err(eraro(
                linio,
                format!("{tipo} ne povas esti {kio}; uzu entjero, teksto, bulea, opo aŭ elekto"),
            ))
        }
    }

    /// Antes de ejecutar, revisa cada `kongruu`:
    /// - que las variantes nombradas existan y tengan la cantidad justa de datos;
    /// - que, si solo hay variantes de un elekto y no hay `alie`, estén TODAS.
    ///   Así olvidarse un caso es un error que se ve enseguida.
    fn kontroli_kongruu(&self, kazoj: &[Kazo], linio: usize) -> Result<(), Eraro> {
        let mut kovritaj: HashMap<&str, HashSet<&str>> = HashMap::new(); // "kovritaj" = "cubiertas"
        let mut havas_alie = false;
        let mut havas_valorojn = false;
        for kazo in kazoj {
            match &kazo.ŝablono {
                Ŝablono::Ĉio => havas_alie = true,
                Ŝablono::Valoro(_) => havas_valorojn = true,
                Ŝablono::Varianto { elekto, varianto, ligoj, linio } => {
                    let Some(difino) = self.elektoj.get(elekto) else {
                        return Err(eraro(*linio, format!("Nekonata elekto '{elekto}'")));
                    };
                    let Some(v) = difino.variantoj.iter().find(|v| &v.nomo == varianto) else {
                        return Err(eraro(*linio, format!("La elekto '{elekto}' ne havas varianton '{varianto}'")));
                    };
                    if ligoj.len() != v.kampoj.len() {
                        return Err(eraro(
                            *linio,
                            format!(
                                "'{elekto}.{varianto}' havas {} datumo(j)n, sed la ŝablono donas {} nomo(j)n",
                                v.kampoj.len(),
                                ligoj.len()
                            ),
                        ));
                    }
                    kovritaj.entry(elekto.as_str()).or_default().insert(varianto.as_str());
                }
            }
        }
        if !havas_alie && !havas_valorojn && kovritaj.len() == 1 {
            let (elekto, kovritaj) = kovritaj.into_iter().next().unwrap();
            let mankantaj: Vec<&str> = self.elektoj[elekto]
                .variantoj
                .iter()
                .map(|v| v.nomo.as_str())
                .filter(|v| !kovritaj.contains(v))
                .collect();
            if !mankantaj.is_empty() {
                return Err(eraro(
                    linio,
                    format!(
                        "'kongruu' ne kovras ĉiujn variantojn de '{elekto}': mankas {}. Aldonu ilin aŭ 'alie'",
                        mankantaj.join(", ")
                    ),
                ));
            }
        }
        Ok(())
    }

    // ---------- Instrucciones ----------

    /// Ejecuta una instrucción.
    fn plenumi(&mut self, o: &Ordono) -> Result<(), Interrompo> {
        match o {
            Ordono::Estu { nomo, tipo, esprimo, linio } => {
                let valoro = self.taksi(esprimo)?;
                let valoro = match tipo {
                    Some(t) => kontroli_tipon(valoro, t, *linio, &format!("La variablo '{nomo}'"))?,
                    None => valoro,
                };
                // Se crea en el ámbito actual. Si ya existía una con el mismo
                // nombre en este ámbito, la nueva la reemplaza (como en Rust).
                self.medioj
                    .last_mut()
                    .expect("ĉiam estas almenaŭ unu medio")
                    .insert(nomo.clone(), Variablo { valoro, tipo: tipo.clone() });
            }

            Ordono::Asigno { nomo, esprimo, linio } => {
                let valoro = self.taksi(esprimo)?;
                let Some(variablo) = self.trovi_variablon(nomo) else {
                    // "Nedeklarita" = "No declarada"; "Uzu 'estu' por krei ĝin" = "Usá 'estu' para crearla"
                    return Err(eraro(*linio, format!("Nedeklarita variablo '{nomo}'. Uzu 'estu' por krei ĝin")).into());
                };
                variablo.valoro = match &variablo.tipo {
                    Some(t) => kontroli_tipon(valoro, t, *linio, &format!("La variablo '{nomo}'"))?,
                    None => valoro,
                };
            }

            Ordono::KampoAsigno { objekto, kampo, esprimo, linio } => {
                let objekto = self.objekto_de(objekto, kampo, *linio)?;
                let valoro = self.taksi(esprimo)?;
                let klaso = objekto.borrow().klaso.clone();
                let Some(deklaro) = klaso.trovi_kampon(kampo) else {
                    return Err(eraro(*linio, format!("La klaso '{}' ne havas kampon '{kampo}'", klaso.nomo)).into());
                };
                let valoro = kontroli_tipon(valoro, &deklaro.tipo, *linio, &format!("La kampo '{kampo}'"))?;
                objekto.borrow_mut().kampoj.insert(kampo.clone(), valoro);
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
                    if !Self::cikla_paŝo(self.bloko(korpo))? {
                        break;
                    }
                }
            }

            Ordono::Haltu { .. } => return Err(Interrompo::Haltu),
            Ordono::Daŭrigu { .. } => return Err(Interrompo::Daŭrigu),

            Ordono::Redonu { esprimo, linio } => {
                let valoro = match esprimo {
                    Some(e) => self.taksi(e)?,
                    None => Valoro::Nenio,
                };
                return Err(Interrompo::Redono(valoro, *linio));
            }

            // Una función definida dentro de un bloque se registra al ejecutarse.
            // (Las del nivel superior ya se registraron en `ruli`.)
            Ordono::Funkcio { .. } => self.difini_funkcion(o),

            // Clases, interfaces y elektoj ya se registraron en `ruli`.
            Ordono::Klaso(_) | Ordono::Interfaco(_) | Ordono::Elekto(_) => {}

            Ordono::IndeksAsigno { objekto, indekso, esprimo, linio } => {
                let kolekto = self.taksi(objekto)?;
                let indekso = self.taksi(indekso)?;
                let valoro = self.taksi(esprimo)?;
                kolektoj::agordi_indekson(&kolekto, &indekso, valoro, *linio)?;
            }

            // por x en kolekto { }        → x es cada elemento (en un vortaro, cada clave)
            // por i, x en kolekto { }     → i es la posición (en un vortaro, la clave) y x el valor
            Ordono::Por { variabloj, kolekto, korpo, linio } => {
                let kolekto = self.taksi(kolekto)?;
                let estas_vortaro = matches!(kolekto, Valoro::Vortaro(_));
                for (unua, dua) in kolektoj::eroj_por_iteri(&kolekto, *linio)? {
                    let mut medio = HashMap::new();
                    if variabloj.len() == 2 {
                        medio.insert(variabloj[0].clone(), Variablo { valoro: unua, tipo: None });
                        medio.insert(variabloj[1].clone(), Variablo { valoro: dua, tipo: None });
                    } else {
                        let valoro = if estas_vortaro { unua } else { dua };
                        medio.insert(variabloj[0].clone(), Variablo { valoro, tipo: None });
                    }
                    if !Self::cikla_paŝo(self.bloko_kun(medio, korpo))? {
                        break;
                    }
                }
            }

            Ordono::Kongruu { esprimo, kazoj, linio } => {
                let valoro = self.taksi(esprimo)?;
                for kazo in kazoj {
                    if let Some(ligoj) = self.kongruas(&kazo.ŝablono, &valoro)? {
                        return self.bloko_kun(ligoj, &kazo.korpo);
                    }
                }
                return Err(eraro(
                    *linio,
                    format!("Neniu kazo de 'kongruu' kongruas kun la valoro {valoro}; aldonu 'alie'"),
                )
                .into());
            }
        }
        Ok(())
    }

    /// Ejecuta un bloque en un ámbito nuevo, y saca ese ámbito al terminar,
    /// INCLUSO si hubo un error o un `redonu` en el medio.
    fn bloko(&mut self, ordonoj: &[Ordono]) -> Result<(), Interrompo> {
        self.bloko_kun(HashMap::new(), ordonoj)
    }

    /// Interpreta el resultado de una vuelta de un ciclo:
    /// - terminó normal o con `daŭrigu` → seguir (`true`);
    /// - terminó con `haltu` → cortar el ciclo (`false`);
    /// - error o `redonu` → se pasa hacia afuera.
    /// "cikla paŝo" = "paso del ciclo".
    fn cikla_paŝo(rezulto: Result<(), Interrompo>) -> Result<bool, Interrompo> {
        match rezulto {
            Ok(()) | Err(Interrompo::Daŭrigu) => Ok(true),
            Err(Interrompo::Haltu) => Ok(false),
            Err(alia) => Err(alia),
        }
    }

    /// Como `bloko`, pero el ámbito nuevo empieza con algunas variables
    /// (la variable del `por`, o los nombres de un caso de `kongruu`).
    fn bloko_kun(&mut self, medio: HashMap<String, Variablo>, ordonoj: &[Ordono]) -> Result<(), Interrompo> {
        self.medioj.push(medio);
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

    /// ¿El valor encaja en el patrón? Si sí, devuelve las variables que crea
    /// (los nombres entre paréntesis reciben los datos de la variante).
    fn kongruas(&mut self, ŝablono: &Ŝablono, valoro: &Valoro) -> Result<Option<HashMap<String, Variablo>>, Eraro> {
        Ok(match ŝablono {
            Ŝablono::Ĉio => Some(HashMap::new()),
            Ŝablono::Valoro(e) => {
                let atendata = self.taksi(e)?;
                egalas(&atendata, valoro).then(HashMap::new)
            }
            Ŝablono::Varianto { elekto, varianto, ligoj, .. } => match valoro {
                Valoro::Elekto(e) if &e.elekto == elekto && &e.varianto == varianto => Some(
                    ligoj
                        .iter()
                        .zip(&e.datumoj)
                        .filter(|(nomo, _)| nomo.as_str() != "_") // `_` = no me interesa este dato
                        .map(|(nomo, d)| (nomo.clone(), Variablo { valoro: d.clone(), tipo: None }))
                        .collect(),
                ),
                _ => None,
            },
        })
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
                if self.klasoj.contains_key(nomo) {
                    return Err(eraro(*linio, format!("'{nomo}' estas klaso; kreu objekton per 'nova {nomo}(...)'")));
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

            Esprimo::Binara { op: Operatoro::En, maldekstra, dekstra, linio } => {
                let ero = self.taksi(maldekstra)?;
                let kolekto = self.taksi(dekstra)?;
                Ok(Valoro::Bulea(kolektoj::enhavas(&kolekto, &ero, *linio)?))
            }

            Esprimo::Binara { op, maldekstra, dekstra, linio } => {
                let m = self.taksi(maldekstra)?;
                let d = self.taksi(dekstra)?;
                binara_operacio(*op, m, d, *linio)
            }

            Esprimo::Alvoko { nomo, argumentoj, linio } => {
                let Some(funkcio) = self.funkcioj.get(nomo).cloned() else {
                    // Si el usuario no definió una función con ese nombre,
                    // se busca entre las funciones que trae el lenguaje.
                    if let Some(rezulto) = self.enkonstruita(nomo, argumentoj, *linio) {
                        return rezulto;
                    }
                    if self.klasoj.contains_key(nomo) {
                        return Err(eraro(*linio, format!("'{nomo}' estas klaso; uzu 'nova {nomo}(...)'")));
                    }
                    return Err(eraro(*linio, format!("Nekonata funkcio '{nomo}'")));
                };
                self.voki(&funkcio, nomo, argumentoj, *linio, None)
            }

            // ----- Colecciones -----

            Esprimo::Listo { elementoj, .. } => {
                let eroj = elementoj.iter().map(|e| self.taksi(e)).collect::<Result<Vec<_>, _>>()?;
                Ok(Valoro::Listo(Sekvenco::nova(eroj)))
            }

            Esprimo::Vortaro { paroj, linio } => {
                let v = VortaroDatumoj::nova();
                for (k, val) in paroj {
                    let k = self.taksi(k)?;
                    let val = self.taksi(val)?;
                    kolektoj::meti_en_vortaron(&v, &k, val, *linio)?;
                }
                Ok(Valoro::Vortaro(v))
            }

            Esprimo::Opo { elementoj, .. } => {
                let eroj = elementoj.iter().map(|e| self.taksi(e)).collect::<Result<Vec<_>, _>>()?;
                Ok(Valoro::Opo(Rc::new(eroj)))
            }

            Esprimo::Intervalo { komenco, fino, inkluziva, linio } => {
                match (self.taksi(komenco)?, self.taksi(fino)?) {
                    (Valoro::Entjero(a), Valoro::Entjero(b)) => {
                        // a..=b es lo mismo que a..(b+1)
                        let b = if *inkluziva { b.saturating_add(1) } else { b };
                        Ok(Valoro::Intervalo(a, b))
                    }
                    (a, b) => Err(eraro(
                        *linio,
                        format!("Intervalo bezonas entjerojn, sed ricevis {} kaj {}", a.tipo_nomo(), b.tipo_nomo()),
                    )),
                }
            }

            Esprimo::Indeksado { objekto, indekso, linio } => {
                let kolekto = self.taksi(objekto)?;
                let indekso = self.taksi(indekso)?;
                kolektoj::indeksi(&kolekto, &indekso, *linio)
            }

            // ----- Objetos -----

            Esprimo::Nova { klaso, argumentoj, linio } => self.krei_objekton(klaso, argumentoj, *linio),

            Esprimo::Mem { linio } => match &self.mem {
                Some(kunteksto) => Ok(Valoro::Objekto(kunteksto.objekto.clone())),
                None => Err(eraro(*linio, "'mem' nur eblas ene de metodo")),
            },

            Esprimo::Atingo { objekto, kampo, linio } => {
                // `Koloro.Ruĝa`: una variante de elekto sin datos.
                if let Some(elekto) = self.elekto_nomo(objekto) {
                    return self.krei_elekton(&elekto, kampo, None, *linio);
                }
                let valoro = self.taksi(objekto)?;
                if !matches!(valoro, Valoro::Objekto(_) | Valoro::Nenio) {
                    // `l.longo` sin paréntesis: un método de colección usado como campo.
                    if kolektoj::havas_metodon(&valoro, kampo) {
                        return Err(eraro(*linio, format!("'{kampo}' estas metodo; voku ĝin per '.{kampo}(...)'")));
                    }
                }
                let objekto = self.objekto_el_valoro(valoro, kampo, *linio)?;
                let o = objekto.borrow();
                if let Some(v) = o.kampoj.get(kampo) {
                    return Ok(v.clone());
                }
                if o.klaso.trovi_metodon(kampo).is_some() {
                    return Err(eraro(*linio, format!("'{kampo}' estas metodo; voku ĝin per '.{kampo}(...)'")));
                }
                Err(eraro(*linio, format!("La klaso '{}' ne havas kampon '{kampo}'", o.klaso.nomo)))
            }

            Esprimo::MetodoAlvoko { objekto, metodo, argumentoj, linio } => {
                // `Formo.Cirklo(2.0)`: una variante de elekto con datos.
                if let Some(elekto) = self.elekto_nomo(objekto) {
                    return self.krei_elekton(&elekto, metodo, Some(argumentoj), *linio);
                }
                let valoro = self.taksi(objekto)?;
                // Listas, textos, diccionarios...: métodos que trae el lenguaje.
                if !matches!(valoro, Valoro::Objekto(_) | Valoro::Nenio) {
                    let args = argumentoj.iter().map(|a| self.taksi(a)).collect::<Result<Vec<_>, _>>()?;
                    return kolektoj::voki_metodon(&valoro, metodo, args, *linio);
                }
                let objekto = self.objekto_el_valoro(valoro, metodo, *linio)?;
                let klaso = objekto.borrow().klaso.clone();
                // Despacho dinámico: se busca desde la clase REAL del objeto.
                // Si `Hundo` redefine `paroli`, se usa el de `Hundo` aunque la
                // variable se haya declarado como `Besto`.
                let Some((m, difina_klaso)) = klaso.trovi_metodon(metodo) else {
                    if klaso.trovi_kampon(metodo).is_some() {
                        return Err(eraro(*linio, format!("'{metodo}' estas kampo, ne metodo")));
                    }
                    return Err(eraro(*linio, format!("La klaso '{}' ne havas metodon '{metodo}'", klaso.nomo)));
                };
                let nomo = format!("{}.{metodo}", difina_klaso.nomo);
                self.voki(&m, &nomo, argumentoj, *linio, Some(MemKunteksto { objekto, klaso: difina_klaso }))
            }

            Esprimo::PatraAlvoko { metodo, argumentoj, linio } => {
                let Some(kunteksto) = self.mem.clone() else {
                    return Err(eraro(*linio, "'patro' nur eblas ene de metodo"));
                };
                let Some(patro) = kunteksto.klaso.patro.clone() else {
                    return Err(eraro(
                        *linio,
                        format!("La klaso '{}' ne havas patran klason ('etendas')", kunteksto.klaso.nomo),
                    ));
                };
                match metodo {
                    // patro.metodo(...): el método del padre, sobre el MISMO objeto.
                    Some(metodo) => {
                        let Some((m, difina_klaso)) = patro.trovi_metodon(metodo) else {
                            return Err(eraro(
                                *linio,
                                format!("La patra klaso '{}' ne havas metodon '{metodo}'", patro.nomo),
                            ));
                        };
                        let nomo = format!("{}.{metodo}", difina_klaso.nomo);
                        let kunteksto = MemKunteksto { objekto: kunteksto.objekto, klaso: difina_klaso };
                        self.voki(&m, &nomo, argumentoj, *linio, Some(kunteksto))
                    }
                    // patro(...): el constructor del padre.
                    None => match patro.trovi_konstruilon() {
                        Some((k, difina_klaso)) => {
                            let nomo = format!("{}.konstruilo", difina_klaso.nomo);
                            let kunteksto = MemKunteksto { objekto: kunteksto.objekto, klaso: difina_klaso };
                            self.voki(&k, &nomo, argumentoj, *linio, Some(kunteksto))
                        }
                        None if argumentoj.is_empty() => Ok(Valoro::Nenio),
                        None => Err(eraro(
                            *linio,
                            format!("La patra klaso '{}' ne havas konstruilon, do 'patro()' ne akceptas argumentojn", patro.nomo),
                        )),
                    },
                }
            }
        }
    }

    /// Funciones que vienen con el lenguaje ("enkonstruitaj" = "incorporadas").
    ///
    /// - `tipo(x)`  → el nombre del tipo de x como texto: "entjero", "listo<teksto>", "Hundo"...
    /// - `longo(x)` → cantidad de letras de un texto o de elementos de una colección.
    /// - `listo(x)`, `aro(x)`, `stako(x)`, `vico(x)` → colección nueva, vacía o
    ///   con los elementos de algo recorrible (`aro([1, 1, 2])`, `listo("abc")`).
    /// - `vortaro()` → diccionario vacío (igual que `{}`).
    ///
    /// Devuelve `None` si `nomo` no es una función incorporada.
    /// Una función del usuario con el mismo nombre tiene prioridad sobre estas.
    fn enkonstruita(&mut self, nomo: &str, argumentoj: &[Esprimo], linio: usize) -> Option<Result<Valoro, Eraro>> {
        // Cuántos argumentos acepta cada una: (mínimo, máximo).
        let (min, maks) = match nomo {
            "tipo" | "longo" => (1, 1),
            "listo" | "aro" | "stako" | "vico" => (0, 1), // vacía, o desde algo recorrible
            "vortaro" => (0, 0),
            _ => return None,
        };
        Some((|| {
            if argumentoj.len() < min || argumentoj.len() > maks {
                let atendataj = if min == maks { min.to_string() } else { format!("{min} aŭ {maks}") };
                let vorto = if maks == 1 && min == 1 { "argumenton" } else { "argumentojn" };
                return Err(eraro(
                    linio,
                    format!("Funkcio '{nomo}' atendas {atendataj} {vorto}, sed ricevis {}", argumentoj.len()),
                ));
            }
            let valoroj = argumentoj.iter().map(|a| self.taksi(a)).collect::<Result<Vec<_>, _>>()?;
            match nomo {
                "tipo" => Ok(Valoro::Teksto(valoroj[0].tipo_nomo())),
                "longo" => Ok(Valoro::Entjero(kolektoj::longo(&valoroj[0], linio)?)),
                "vortaro" => Ok(Valoro::Vortaro(VortaroDatumoj::nova())),
                speco => kolektoj::krei(speco, valoroj.first(), linio),
            }
        })())
    }

    /// Si la expresión es el nombre de un `elekto` (y no hay una variable
    /// con ese nombre), lo devuelve. Así `Formo.Cirklo` se reconoce.
    fn elekto_nomo(&mut self, e: &Esprimo) -> Option<String> {
        match e {
            Esprimo::Variablo { nomo, .. } if self.elektoj.contains_key(nomo) && self.trovi_variablon(nomo).is_none() => {
                Some(nomo.clone())
            }
            _ => None,
        }
    }

    /// Crea un valor de elekto: `Koloro.Ruĝa` o `Formo.Cirklo(2.0)`.
    /// `argumentoj` es `None` si se escribió sin paréntesis.
    fn krei_elekton(&mut self, elekto: &str, varianto: &str, argumentoj: Option<&[Esprimo]>, linio: usize) -> Result<Valoro, Eraro> {
        let difino = self.elektoj[elekto].clone();
        let Some(v) = difino.variantoj.iter().find(|v| v.nomo == varianto) else {
            let ekzistantaj: Vec<&str> = difino.variantoj.iter().map(|v| v.nomo.as_str()).collect();
            return Err(eraro(
                linio,
                format!("La elekto '{elekto}' ne havas varianton '{varianto}' (ĝi havas: {})", ekzistantaj.join(", ")),
            ));
        };
        // `K.A()` con paréntesis vacíos para una variante sin datos también es un error:
        // así cada variante se escribe siempre igual.
        let skribita_kun_krampoj = argumentoj.is_some();
        let argumentoj = argumentoj.unwrap_or(&[]);
        if argumentoj.len() != v.kampoj.len() || (v.kampoj.is_empty() && skribita_kun_krampoj) {
            return Err(eraro(
                linio,
                if v.kampoj.is_empty() {
                    format!("'{elekto}.{varianto}' ne havas datumojn; skribu ĝin sen '()'")
                } else {
                    format!(
                        "'{elekto}.{varianto}' bezonas {} datumo(j)n: {elekto}.{varianto}({})",
                        v.kampoj.len(),
                        v.kampoj.iter().map(|t| t.nomo()).collect::<Vec<_>>().join(", ")
                    )
                },
            ));
        }
        let mut datumoj = Vec::new();
        for (a, t) in argumentoj.iter().zip(&v.kampoj) {
            let valoro = self.taksi(a)?;
            datumoj.push(kontroli_tipon(valoro, t, linio, &format!("Datumo de '{elekto}.{varianto}'"))?);
        }
        Ok(Valoro::Elekto(Rc::new(ElektoValoro {
            elekto: elekto.to_string(),
            varianto: varianto.to_string(),
            datumoj,
        })))
    }

    /// Evalúa una expresión y exige que sea un objeto (para usar `.kampo` o `.metodo()`).
    fn objekto_de(&mut self, e: &Esprimo, kio: &str, linio: usize) -> Result<Rc<RefCell<Objekto>>, Eraro> {
        let valoro = self.taksi(e)?;
        self.objekto_el_valoro(valoro, kio, linio)
    }

    /// Exige que un valor ya calculado sea un objeto.
    fn objekto_el_valoro(&self, valoro: Valoro, kio: &str, linio: usize) -> Result<Rc<RefCell<Objekto>>, Eraro> {
        match valoro {
            Valoro::Objekto(o) => Ok(o),
            // El error más común con objetos: usar una variable que vale nenio.
            Valoro::Nenio => Err(eraro(linio, format!("Ne eblas atingi '{kio}' de nenio"))),
            alia => Err(eraro(
                linio,
                format!("Nur objektoj havas kampojn kaj metodojn, sed ĉi tio estas {}", alia.tipo_nomo()),
            )),
        }
    }

    /// `nova Klaso(argumentoj)`:
    /// 1. Crea el objeto con todos sus campos (los del padre primero), cada uno
    ///    con su valor inicial o el valor por defecto de su tipo.
    /// 2. Llama al constructor (el propio o, si no tiene, el del padre más cercano).
    fn krei_objekton(&mut self, nomo: &str, argumentoj: &[Esprimo], linio: usize) -> Result<Valoro, Eraro> {
        let Some(klaso) = self.klasoj.get(nomo).cloned() else {
            if self.interfacoj.contains_key(nomo) {
                return Err(eraro(linio, format!("Ne eblas krei objekton de interfaco '{nomo}'; uzu klason kiu realigas ĝin")));
            }
            return Err(eraro(linio, format!("Nekonata klaso '{nomo}'")));
        };

        let objekto = Rc::new(RefCell::new(Objekto { klaso: klaso.clone(), kampoj: HashMap::new() }));

        // 1. Campos, desde el padre más lejano hasta esta clase.
        let mut ĉeno = Vec::new(); // "ĉeno" = "cadena" (de herencia)
        let mut k = Some(klaso.clone());
        while let Some(kk) = k {
            k = kk.patro.clone();
            ĉeno.push(kk);
        }
        for kk in ĉeno.into_iter().rev() {
            for kampo in &kk.kampoj {
                let valoro = match &kampo.komenca {
                    Some(e) => {
                        // El valor inicial se evalúa como dentro de un método:
                        // ve `mem` y las variables globales, no las de quien llama a `nova`.
                        let kunteksto = MemKunteksto { objekto: objekto.clone(), klaso: kk.clone() };
                        let v = self.kun_kunteksto(Some(kunteksto), HashMap::new(), |s| s.taksi(e))?;
                        kontroli_tipon(v, &kampo.tipo, kampo.linio, &format!("La kampo '{}'", kampo.nomo))?
                    }
                    None => Valoro::defaŭlta(&kampo.tipo),
                };
                objekto.borrow_mut().kampoj.insert(kampo.nomo.clone(), valoro);
            }
        }

        // 2. Constructor.
        match klaso.trovi_konstruilon() {
            Some((k, difina_klaso)) => {
                let nomo = format!("{}.konstruilo", difina_klaso.nomo);
                let kunteksto = MemKunteksto { objekto: objekto.clone(), klaso: difina_klaso };
                self.voki(&k, &nomo, argumentoj, linio, Some(kunteksto))?;
            }
            None if argumentoj.is_empty() => {}
            None => {
                return Err(eraro(
                    linio,
                    format!("La klaso '{nomo}' ne havas konstruilon, do 'nova {nomo}()' ne akceptas argumentojn"),
                ))
            }
        }
        Ok(Valoro::Objekto(objekto))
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

    /// Ejecuta `f` en un contexto aislado: solo las variables globales más
    /// `lokaj`, y con `mem` cambiado. Después restaura todo como estaba,
    /// PASE LO QUE PASE (aunque `f` termine con error).
    /// "kun kunteksto" = "con contexto".
    fn kun_kunteksto<T>(
        &mut self,
        mem: Option<MemKunteksto>,
        lokaj: HashMap<String, Variablo>,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let ekstera = self.medioj.split_off(1); // todo menos el global
        self.medioj.push(lokaj);
        let antaŭa_mem = std::mem::replace(&mut self.mem, mem);

        let rezulto = f(self);

        self.mem = antaŭa_mem;
        self.medioj.truncate(1);
        self.medioj.extend(ekstera);
        rezulto
    }

    /// Llama a una función, método o constructor.
    ///
    /// Pasos:
    /// 1. Chequear la cantidad de argumentos.
    /// 2. Evaluar los argumentos (en el contexto de quien llama) y chequear sus tipos.
    /// 3. Ejecutar el cuerpo en un contexto aislado: solo las variables globales,
    ///    los parámetros y, si es un método, `mem`. La función no ve las
    ///    variables locales de quien la llamó.
    /// 4. Chequear el valor devuelto contra el tipo de retorno declarado.
    fn voki(
        &mut self,
        funkcio: &Metodo,
        nomo: &str,
        argumentoj: &[Esprimo],
        linio: usize,
        mem: Option<MemKunteksto>,
    ) -> Result<Valoro, Eraro> {
        // 1.
        if argumentoj.len() != funkcio.parametroj.len() {
            return Err(eraro(
                linio,
                // Esperanto: 1 argumenton (singular), 2 argumentojn (plural).
                format!(
                    "Funkcio '{nomo}' atendas {} {}, sed ricevis {}",
                    funkcio.parametroj.len(),
                    if funkcio.parametroj.len() == 1 { "argumenton" } else { "argumentojn" },
                    argumentoj.len()
                ),
            ));
        }

        // 2.
        let mut lokaj = HashMap::new();
        for (argumento, parametro) in argumentoj.iter().zip(&funkcio.parametroj) {
            let valoro = self.taksi(argumento)?;
            let valoro = kontroli_tipon(
                valoro,
                &parametro.tipo,
                linio,
                &format!("La parametro '{}' de '{nomo}'", parametro.nomo),
            )?;
            lokaj.insert(parametro.nomo.clone(), Variablo { valoro, tipo: Some(parametro.tipo.clone()) });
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
        let rezulto = self.kun_kunteksto(mem, lokaj, |s| {
            for o in &funkcio.korpo {
                match s.plenumi(o) {
                    Ok(()) => {}
                    Err(Interrompo::Redono(v, l)) => return Ok(Some((v, l))),
                    Err(Interrompo::Eraro(e)) => return Err(e),
                    // El parser ya impide que salgan de una función; solo por seguridad.
                    Err(Interrompo::Haltu | Interrompo::Daŭrigu) => {
                        return Err(eraro(linio, "'haltu' kaj 'daŭrigu' nur eblas ene de ciklo"))
                    }
                }
            }
            Ok(None)
        });
        self.profundo -= 1;

        // 4.
        match (rezulto?, &funkcio.redonas) {
            (Some((v, l)), Some(t)) => kontroli_tipon(v, t, l, &format!("La redonata valoro de '{nomo}'")),
            (Some((v, _)), None) => Ok(v),
            (None, Some(t)) => Err(eraro(
                linio,
                format!("Funkcio '{nomo}' devas redoni valoron de tipo {}, sed finiĝis sen 'redonu'", t.nomo()),
            )),
            (None, None) => Ok(Valoro::Nenio),
        }
    }
}

/// "paroli(a: entjero): teksto", para mensajes de error de interfaces.
fn subskribo_teksto(nomo: &str, parametroj: &[Parametro], redonas: Option<&Tipo>) -> String {
    let p: Vec<String> = parametroj.iter().map(|p| format!("{}: {}", p.nomo, p.tipo.nomo())).collect();
    match redonas {
        Some(t) => format!("{nomo}({}): {}", p.join(", "), t.nomo()),
        None => format!("{nomo}({})", p.join(", ")),
    }
}

/// Chequea (y si hace falta convierte) un valor contra un tipo declarado.
/// `kio` describe qué se está chequeando, para el mensaje de error.
/// "kontroli tipon" = "controlar el tipo"; "kio" = "qué".
fn kontroli_tipon(valoro: Valoro, tipo: &Tipo, linio: usize, kio: &str) -> Result<Valoro, Eraro> {
    let tipo_nomo = valoro.tipo_nomo();
    valoro.konverti_al(tipo).ok_or_else(|| {
        eraro(linio, format!("{kio} devas esti de tipo {}, sed ricevis valoron de tipo {tipo_nomo}", tipo.nomo()))
    })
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

        // [1, 2] + [3] → [1, 2, 3] (una lista NUEVA; las originales no cambian)
        (Aldono, Listo(a), Listo(b)) => {
            let eroj: Vec<Valoro> = a.borrow().eroj.iter().chain(b.borrow().eroj.iter()).cloned().collect();
            Ok(Listo(Sekvenco::nova(eroj)))
        }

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
/// el otro real (2 == 2.0 es vera); los objetos, por identidad
/// (¿es el MISMO objeto?); otros tipos distintos nunca son iguales.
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

    // ---------- Clases y objetos ----------

    const BESTOJ: &str = r#"
        interfaco Parolanto {
            funkcio paroli(): teksto;
        }

        klaso Besto {
            nomo: teksto;
            kruroj: entjero = 4;

            konstruilo(nomo: teksto) {
                mem.nomo = nomo;
            }

            funkcio priskribi(): teksto {
                redonu mem.nomo + " havas " + mem.kruroj + " krurojn";
            }

            funkcio paroli(): teksto {
                redonu "...";
            }
        }

        klaso Hundo etendas Besto realigas Parolanto {
            funkcio paroli(): teksto {
                redonu "Hup hup!";
            }
        }

        klaso Birdo etendas Besto realigas Parolanto {
            flugas: bulea = vera;

            konstruilo(nomo: teksto) {
                patro(nomo);
                mem.kruroj = 2;
            }

            funkcio paroli(): teksto {
                redonu "Pip! (kaj ne " + patro.paroli() + ")";
            }
        }
    "#;

    fn kun_bestoj(kodo: &str) -> Result<String, Eraro> {
        ruli(&format!("{BESTOJ}\n{kodo}"))
    }

    #[test]
    fn objekto_kaj_kampoj() {
        assert_eq!(kun_bestoj(r#"estu b = nova Besto("Kato"); presu b.nomo; presu b.kruroj;"#).unwrap(), "Kato\n4\n");
    }

    /// Un método heredado ve los campos del objeto real.
    #[test]
    fn heredado_metodo() {
        assert_eq!(
            kun_bestoj(r#"presu nova Hundo("Rex").priskribi();"#).unwrap(),
            "Rex havas 4 krurojn\n"
        );
    }

    /// `patro(nomo)` llama al constructor del padre; `patro.paroli()` al método del padre.
    #[test]
    fn patro_konstruilo_kaj_metodo() {
        assert_eq!(
            kun_bestoj(r#"estu b = nova Birdo("Tweety"); presu b.priskribi(); presu b.paroli();"#).unwrap(),
            "Tweety havas 2 krurojn\nPip! (kaj ne ...)\n"
        );
    }

    /// Despacho dinámico: la variable es de tipo interfaz, pero se ejecuta el
    /// método de la clase real de cada objeto.
    #[test]
    fn dinamika_elekto_de_metodo() {
        let kodo = r#"
            funkcio aŭdi(p: Parolanto) { presu p.paroli(); }
            aŭdi(nova Hundo("Rex"));
            aŭdi(nova Birdo("Tweety"));
            estu b: Besto = nova Hundo("Max");
            presu b.paroli();
        "#;
        assert_eq!(kun_bestoj(kodo).unwrap(), "Hup hup!\nPip! (kaj ne ...)\nHup hup!\n");
    }

    /// Los objetos se comparten por referencia.
    #[test]
    fn objektoj_estas_referencoj() {
        let kodo = r#"
            estu a = nova Hundo("Rex");
            estu b = a;
            b.nomo = "Max";
            presu a.nomo;
            presu a == b;
            presu a == nova Hundo("Max");
        "#;
        assert_eq!(kun_bestoj(kodo).unwrap(), "Max\nvera\nmalvera\n");
    }

    /// Una función que recibe un objeto puede modificarlo.
    #[test]
    fn funkcio_ŝanĝas_objekton() {
        let kodo = r#"
            funkcio renomi(b: Besto, nova_nomo: teksto) { b.nomo = nova_nomo; }
            estu h = nova Hundo("Rex");
            renomi(h, "Bobi");
            presu h.nomo;
        "#;
        assert_eq!(kun_bestoj(kodo).unwrap(), "Bobi\n");
    }

    #[test]
    fn presi_objekton() {
        assert_eq!(
            kun_bestoj(r#"presu nova Birdo("Tweety");"#).unwrap(),
            "Birdo { nomo: \"Tweety\", kruroj: 2, flugas: vera }\n"
        );
    }

    /// Objetos dentro de objetos, `nenio` como valor por defecto, y cadenas de `.`
    #[test]
    fn nestitaj_objektoj() {
        let kodo = r#"
            klaso Nodo {
                valoro: entjero;
                sekva: Nodo;
                konstruilo(valoro: entjero, sekva: Nodo) { mem.valoro = valoro; mem.sekva = sekva; }
            }
            estu listo = nova Nodo(1, nova Nodo(2, nova Nodo(3, nenio)));
            presu listo.sekva.sekva.valoro;
            estu n = listo;
            estu sumo = 0;
            dum n != nenio { sumo = sumo + n.valoro; n = n.sekva; }
            presu sumo;
        "#;
        assert_eq!(ruli(kodo).unwrap(), "3\n6\n");
    }

    /// Las clases se pueden usar antes de su definición, y el padre puede estar abajo.
    #[test]
    fn klasoj_difinitaj_poste() {
        let kodo = r#"
            presu nova B().saluti();
            klaso B etendas A { }
            klaso A { funkcio saluti(): teksto { redonu "saluton"; } }
        "#;
        assert_eq!(ruli(kodo).unwrap(), "saluton\n");
    }

    /// Un método que se llama a sí mismo a través de `mem`, con recursión.
    #[test]
    fn mem_metodo_rekursio() {
        let kodo = r#"
            klaso Kalkulilo {
                funkcio fakt(n: entjero): entjero {
                    se n <= 1 { redonu 1; }
                    redonu n * mem.fakt(n - 1);
                }
            }
            presu nova Kalkulilo().fakt(5);
        "#;
        assert_eq!(ruli(kodo).unwrap(), "120\n");
    }

    /// Dentro de un método heredado, `patro` es el padre de la clase donde
    /// está ESCRITO el método, no el padre de la clase del objeto.
    #[test]
    fn patro_estas_relativa_al_difina_klaso() {
        let kodo = r#"
            klaso A { funkcio nomo(): teksto { redonu "A"; } }
            klaso B etendas A { funkcio nomo(): teksto { redonu "B>" + patro.nomo(); } }
            klaso C etendas B { funkcio nomo(): teksto { redonu "C>" + patro.nomo(); } }
            presu nova C().nomo();
        "#;
        assert_eq!(ruli(kodo).unwrap(), "C>B>A\n");
    }

    /// Una clase sin constructor usa el del padre.
    #[test]
    fn heredita_konstruilo() {
        assert_eq!(kun_bestoj(r#"presu nova Hundo("Rex").nomo;"#).unwrap(), "Rex\n");
    }

    // ---------- Errores con clases ----------

    #[test]
    fn interfacaj_eraroj() {
        assert_eq!(
            eraro_de("interfaco I { funkcio f(): entjero; }\nklaso A realigas I { }"),
            "La klaso 'A' realigas 'I', sed mankas la metodo 'f(): entjero'"
        );
        assert_eq!(
            eraro_de("interfaco I { funkcio f(x: entjero): entjero; }\nklaso A realigas I { funkcio f(x: teksto): entjero { redonu 1; } }"),
            "La metodo 'f' de 'A' ne kongruas kun la interfaco 'I': atendis 'f(x: entjero): entjero', sed trovis 'f(x: teksto): entjero'"
        );
        assert_eq!(eraro_de("klaso A realigas I { }"), "Nekonata interfaco 'I'");
        assert_eq!(
            eraro_de("klaso B { }\nklaso A realigas B { }"),
            "'B' estas klaso; por klasoj uzu 'etendas', ne 'realigas'"
        );
        assert_eq!(
            eraro_de("interfaco I { }\nklaso A etendas I { }"),
            "'I' estas interfaco; por interfacoj uzu 'realigas', ne 'etendas'"
        );
        assert_eq!(
            eraro_de("interfaco I { }\nestu x = nova I();"),
            "Ne eblas krei objekton de interfaco 'I'; uzu klason kiu realigas ĝin"
        );
    }

    #[test]
    fn heredadaj_eraroj() {
        assert_eq!(eraro_de("klaso A etendas Nenia { }"), "Nekonata patra klaso 'Nenia'");
        assert_eq!(
            eraro_de("klaso A etendas B { }\nklaso B etendas A { }"),
            "Cikla heredado: la klaso 'A' heredas (nerekte) de si mem"
        );
        assert_eq!(
            eraro_de("klaso A { x: entjero; }\nklaso B etendas A { x: entjero; }"),
            "La kampo 'x' jam ekzistas en la patra klaso 'A'"
        );
        assert_eq!(
            eraro_de("klaso A { x: entjero; funkcio x() { } }"),
            "La klaso 'A' jam havas membron 'x'"
        );
        assert_eq!(
            eraro_de("klaso A { funkcio f() { presu patro.f(); } }\nnova A().f();"),
            "La klaso 'A' ne havas patran klason ('etendas')"
        );
    }

    #[test]
    fn objektaj_rultempaj_eraroj() {
        assert_eq!(eraro_de("estu x = nova Nenia();"), "Nekonata klaso 'Nenia'");
        assert_eq!(kun_bestoj(r#"presu nova Hundo("R").koloro;"#).unwrap_err().mesaĝo, "La klaso 'Hundo' ne havas kampon 'koloro'");
        assert_eq!(kun_bestoj(r#"nova Hundo("R").koloro = 1;"#).unwrap_err().mesaĝo, "La klaso 'Hundo' ne havas kampon 'koloro'");
        assert_eq!(kun_bestoj(r#"nova Hundo("R").kuri();"#).unwrap_err().mesaĝo, "La klaso 'Hundo' ne havas metodon 'kuri'");
        assert_eq!(kun_bestoj(r#"presu nova Hundo("R").paroli;"#).unwrap_err().mesaĝo, "'paroli' estas metodo; voku ĝin per '.paroli(...)'");
        assert_eq!(kun_bestoj(r#"nova Hundo("R").nomo();"#).unwrap_err().mesaĝo, "'nomo' estas kampo, ne metodo");
        assert_eq!(
            kun_bestoj(r#"nova Hundo("R").kruroj = "kvar";"#).unwrap_err().mesaĝo,
            "La kampo 'kruroj' devas esti de tipo entjero, sed ricevis valoron de tipo teksto"
        );
        assert_eq!(eraro_de("estu b = nenio;\npresu b.nomo;"), "Ne eblas atingi 'nomo' de nenio");
        assert_eq!(eraro_de("estu x = 5;\npresu x.nomo;"), "Nur objektoj havas kampojn kaj metodojn, sed ĉi tio estas entjero");
        assert_eq!(
            kun_bestoj(r#"estu p: Parolanto = 5;"#).unwrap_err().mesaĝo,
            "La variablo 'p' devas esti de tipo Parolanto, sed ricevis valoron de tipo entjero"
        );
        assert_eq!(
            kun_bestoj(r#"estu h: Hundo = nova Birdo("T");"#).unwrap_err().mesaĝo,
            "La variablo 'h' devas esti de tipo Hundo, sed ricevis valoron de tipo Birdo"
        );
        assert_eq!(
            kun_bestoj(r#"nova Hundo();"#).unwrap_err().mesaĝo,
            "Funkcio 'Besto.konstruilo' atendas 1 argumenton, sed ricevis 0"
        );
        assert_eq!(
            eraro_de("klaso A { }\nnova A(1);"),
            "La klaso 'A' ne havas konstruilon, do 'nova A()' ne akceptas argumentojn"
        );
        assert_eq!(eraro_de("klaso A { }\npresu A;"), "'A' estas klaso; kreu objekton per 'nova A(...)'");
        assert_eq!(eraro_de("klaso A { }\nA();"), "'A' estas klaso; uzu 'nova A(...)'");
    }

    /// Un tipo desconocido se detecta ANTES de ejecutar: no se imprime nada.
    #[test]
    fn nekonata_tipo_antaŭ_ruli() {
        let e = ruli("presu 1;\nestu a: nombro = 1;").unwrap_err();
        assert_eq!(
            e.mesaĝo,
            "Nekonata tipo 'nombro'. Uzu entjero, reelo, teksto, bulea, kolekton, aŭ nomon de klaso, interfaco aŭ elekto"
        );
        assert_eq!(e.linio, 2);
    }

    // ---------- Funciones incorporadas ----------

    #[test]
    fn tipo_funkcio() {
        let p = r#"
            klaso Besto { }
            klaso Hundo etendas Besto { }
            presu tipo(5);
            presu tipo(3.14);
            presu tipo("saluton");
            presu tipo(vera);
            presu tipo(nenio);
            presu tipo(nova Hundo());
            estu b: Besto = nova Hundo();
            presu tipo(b);
            presu tipo(tipo(1));
        "#;
        assert_eq!(ruli(p).unwrap(), "entjero\nreelo\nteksto\nbulea\nnenio\nHundo\nHundo\nteksto\n");
    }

    #[test]
    fn longo_funkcio() {
        assert_eq!(ruli(r#"presu longo("saluton");"#).unwrap(), "7\n");
        assert_eq!(ruli(r#"presu longo("");"#).unwrap(), "0\n");
        // Cuenta caracteres, no bytes.
        assert_eq!(ruli(r#"presu longo("ĉu ŝi?");"#).unwrap(), "6\n");
        assert_eq!(ruli(r#"estu t = "abc"; presu longo(t + t) * 2;"#).unwrap(), "12\n");
    }

    #[test]
    fn enkonstruitaj_eraroj() {
        assert_eq!(eraro_de("presu longo(42);"), "'longo' ne funkcias kun entjero");
        assert_eq!(eraro_de("presu tipo();"), "Funkcio 'tipo' atendas 1 argumenton, sed ricevis 0");
        assert_eq!(eraro_de(r#"presu longo("a", "b");"#), "Funkcio 'longo' atendas 1 argumenton, sed ricevis 2");
    }

    /// Si el usuario define su propia `longo`, se usa la suya.
    #[test]
    fn uzanta_funkcio_havas_prioritaton() {
        assert_eq!(ruli("funkcio longo(x: entjero): entjero { redonu 99; }\npresu longo(1);").unwrap(), "99\n");
    }

    // ---------- Colecciones ----------

    #[test]
    fn listoj() {
        let p = r#"
            estu l = [3, 1, 2];
            l.aldoni(5);
            l[0] = 10;
            presu l;
            presu l[0];
            presu l[-1];
            presu l[1..3];
            presu longo(l);
            presu l.forpreni();
            l.enmeti(0, 7);
            presu l;
            l.ordigi();
            presu l;
            l.renversi();
            presu l.kunigi(" > ");
            presu l.trovi(2);
            presu l.trovi(99);
            presu [1, 2] + [3];
            presu [1, [2, 3], "a"];
            presu [];
        "#;
        assert_eq!(
            ruli(p).unwrap(),
            "[10, 1, 2, 5]\n10\n5\n[1, 2]\n4\n5\n[7, 10, 1, 2]\n[1, 2, 7, 10]\n10 > 7 > 2 > 1\n2\n-1\n[1, 2, 3]\n[1, [2, 3], \"a\"]\n[]\n"
        );
    }

    /// Las listas son referencias: dos variables, la misma lista.
    #[test]
    fn listoj_estas_referencoj() {
        assert_eq!(ruli("estu a = [1];\nestu b = a;\nb.aldoni(2);\npresu a;").unwrap(), "[1, 2]\n");
        // kopio() crea una lista independiente
        assert_eq!(ruli("estu a = [1];\nestu b = a.kopio();\nb.aldoni(2);\npresu a;").unwrap(), "[1]\n");
        // == compara el contenido
        assert_eq!(ruli("presu [1, 2] == [1, 2];\npresu [1] == [2];").unwrap(), "vera\nmalvera\n");
    }

    #[test]
    fn tipigitaj_listoj() {
        assert_eq!(ruli("estu l: listo<entjero> = [1, 2];\nl.aldoni(3);\npresu l;\npresu tipo(l);").unwrap(), "[1, 2, 3]\nlisto<entjero>\n");
        assert_eq!(
            eraro_de("estu l: listo<entjero> = [1];\nl.aldoni(\"du\");"),
            "Tiu listo akceptas nur entjero, sed ricevis valoron de tipo teksto"
        );
        assert_eq!(
            eraro_de("estu l: listo<entjero> = [1, \"du\"];"),
            "La variablo 'l' devas esti de tipo listo<entjero>, sed ricevis valoron de tipo listo"
        );
        assert_eq!(eraro_de("estu l: listo<entjero> = [1];\nl[0] = vera;"), "Tiu listo akceptas nur entjero, sed ricevis valoron de tipo bulea");
        // entjero → reelo se convierte
        assert_eq!(ruli("estu l: listo<reelo> = [1, 2];\npresu l;").unwrap(), "[1.0, 2.0]\n");
        // parámetros con tipo de colección
        assert_eq!(
            ruli("funkcio sumo(l: listo<entjero>): entjero { estu s = 0; por x en l { s = s + x; } redonu s; }\npresu sumo([1, 2, 3]);").unwrap(),
            "6\n"
        );
    }

    #[test]
    fn vortaroj() {
        let p = r#"
            estu aĝoj = {"Diego": 30, "Ana": 25};
            aĝoj["Juan"] = 40;
            aĝoj["Ana"] = 26;
            presu aĝoj;
            presu aĝoj["Diego"];
            presu "Ana" en aĝoj;
            presu "Pedro" en aĝoj;
            presu aĝoj.akiri("Pedro", 0);
            presu aĝoj.forigi("Juan");
            presu aĝoj.ŝlosiloj();
            presu aĝoj.valoroj();
            presu longo(aĝoj);
            por nomo, aĝo en aĝoj { presu nomo + "=" + aĝo; }
            por nomo en aĝoj { presu nomo; }
            estu v: vortaro<teksto, entjero> = {};
            v["x"] = 1;
            presu v;
            presu {(1, 2): "a"}[(1, 2)];
        "#;
        assert_eq!(
            ruli(p).unwrap(),
            "{\"Diego\": 30, \"Ana\": 26, \"Juan\": 40}\n30\nvera\nmalvera\n0\n40\n[\"Diego\", \"Ana\"]\n[30, 26]\n2\nDiego=30\nAna=26\nDiego\nAna\n{\"x\": 1}\na\n"
        );
        assert_eq!(
            eraro_de("estu v = {\"a\": 1};\npresu v[\"b\"];"),
            "La ŝlosilo \"b\" ne ekzistas en la vortaro; uzu '.havas()' aŭ '.akiri(ŝlosilo, defaŭlto)'"
        );
        assert_eq!(eraro_de("estu v = {[1]: 2};"), "listo ne povas esti ŝlosilo de vortaro; uzu entjeron, tekston, bulean aŭ opon de tiuj");
        assert_eq!(eraro_de("estu v: vortaro<teksto, entjero> = {};\nv[1] = 2;"), "La ŝlosiloj de tiu vortaro estas teksto, sed ricevis entjero");
        assert_eq!(eraro_de("estu v: vortaro<reelo, entjero> = {};"), "reelo ne povas esti ŝlosilo de vortaro; uzu entjero, teksto, bulea, opo aŭ elekto");
    }

    #[test]
    fn aroj() {
        let p = r#"
            estu a = aro([1, 2, 2, 3, 1]);
            presu a;
            presu a.aldoni(4);
            presu a.aldoni(1);
            presu 2 en a;
            presu a.forigi(2);
            presu a;
            estu b = aro([3, 4, 5]);
            presu a.unio(b);
            presu a.komunaĵo(b);
            presu a.diferenco(b);
            presu aro("abrakadabra");
            presu aro([1, 2]) == aro([2, 1]);
        "#;
        assert_eq!(
            ruli(p).unwrap(),
            "aro{1, 2, 3}\nvera\nmalvera\nvera\nvera\naro{1, 3, 4}\naro{1, 3, 4, 5}\naro{3, 4}\naro{1}\naro{\"a\", \"b\", \"r\", \"k\", \"d\"}\nvera\n"
        );
    }

    #[test]
    fn opoj() {
        let p = r#"
            funkcio dividi(a: entjero, b: entjero): opo<entjero, entjero> { redonu (a / b, a % b); }
            estu r = dividi(17, 5);
            presu r;
            presu r[0];
            presu r[1];
            presu (1,);
            presu ();
            presu (1, "a") == (1, "a");
            presu tipo(r);
        "#;
        assert_eq!(ruli(p).unwrap(), "(3, 2)\n3\n2\n(1,)\n()\nvera\nopo\n");
        assert_eq!(eraro_de("estu o = (1, 2);\no[0] = 5;"), "Opoj ne ŝanĝeblas; kreu novan opon");
        assert_eq!(
            eraro_de(r#"estu o: opo<entjero, teksto> = (1, 2);"#),
            "La variablo 'o' devas esti de tipo opo<entjero, teksto>, sed ricevis valoron de tipo opo"
        );
    }

    #[test]
    fn stakoj_kaj_vicoj() {
        let p = r#"
            estu s: stako<teksto> = stako();
            s.puŝi("a"); s.puŝi("b"); s.puŝi("c");
            presu s;
            presu s.supro();
            presu s.forpreni();
            presu s.forpreni();
            presu s.longo();
            estu v = vico([1, 2]);
            v.envicigi(3);
            presu v;
            presu v.elvicigi();
            presu v.unua();
            presu v.malplena();
        "#;
        assert_eq!(ruli(p).unwrap(), "stako[\"a\", \"b\", \"c\"]\nc\nc\nb\n1\nvico[1, 2, 3]\n1\n2\nmalvera\n");
        assert_eq!(eraro_de("estu s = stako();\ns.forpreni();"), "La stako estas malplena");
        assert_eq!(eraro_de("estu v = vico();\nv.elvicigi();"), "La vico estas malplena");
        assert_eq!(eraro_de("estu s: stako<entjero> = stako();\ns.puŝi(\"a\");"), "Tiu stako akceptas nur entjero, sed ricevis valoron de tipo teksto");
        assert_eq!(eraro_de("estu s = stako([1]);\npresu s[0];"), "Stakoj ne havas indeksojn; uzu '.supro()' por vidi la supran eron");
        assert_eq!(eraro_de("estu s = stako();\ns.aldoni(1);"), "stako ne havas metodon 'aldoni'");
    }

    #[test]
    fn intervaloj_kaj_por() {
        let p = r#"
            estu sumo = 0;
            por i en 1..=10 { sumo = sumo + i; }
            presu sumo;
            por i en 0..3 { presu i; }
            presu 0..5;
            presu longo(0..5);
            presu 3 en 0..5;
            presu 5 en 0..5;
            presu listo(0..4);
            por i, x en ["a", "b"] { presu i + ":" + x; }
            por c en "ĉu" { presu c; }
        "#;
        assert_eq!(ruli(p).unwrap(), "55\n0\n1\n2\n0..5\n5\nvera\nmalvera\n[0, 1, 2, 3]\n0:a\n1:b\nĉ\nu\n");
        assert_eq!(eraro_de("por x en 5 { }"), "Ne eblas trairi entjero per 'por'");
        assert_eq!(eraro_de("presu 1..\"a\";"), "Intervalo bezonas entjerojn, sed ricevis entjero kaj teksto");
    }

    /// La variable del `por` solo existe adentro, y modificar la lista
    /// dentro del ciclo no lo rompe.
    #[test]
    fn por_amplekso() {
        assert_eq!(eraro_de("por x en [1] { }\npresu x;"), "Nedeklarita variablo 'x'");
        assert_eq!(ruli("estu l = [1, 2];\npor x en l { l.aldoni(x); }\npresu l;").unwrap(), "[1, 2, 1, 2]\n");
    }

    #[test]
    fn tekstoj_kiel_sekvencoj() {
        let p = r#"
            estu t = "Esperanto";
            presu t[0];
            presu t[-1];
            presu t[0..4];
            presu t[4..];
        "#;
        assert_eq!(ruli(p).unwrap(), "E\no\nEspe\nranto\n");
        assert_eq!(ruli(r#"presu "Esperanto"[..3];"#).unwrap(), "Esp\n");
        assert_eq!(ruli("presu [1, 2, 3][1..];\npresu [1, 2, 3][..];\npresu [1, 2, 3][-2..];").unwrap(), "[2, 3]\n[1, 2, 3]\n[2, 3]\n");
        assert_eq!(ruli(r#"presu "ĉiuj"[0];"#).unwrap(), "ĉ\n");
        assert_eq!(ruli(r#"presu "abc"[1..100];"#).unwrap(), "bc\n");
        assert_eq!(ruli(r#"presu "Saluton mondo".dividi(" ");"#).unwrap(), "[\"Saluton\", \"mondo\"]\n");
        assert_eq!(ruli(r#"presu "abc".majuskloj() + "XY".minuskloj();"#).unwrap(), "ABCxy\n");
        assert_eq!(ruli(r#"presu "  a  ".senspacigi() + "|";"#).unwrap(), "a|\n");
        assert_eq!(ruli(r#"presu "mondo" en "saluton mondo";"#).unwrap(), "vera\n");
        assert_eq!(ruli(r#"presu "a-b-c".anstataŭigi("-", "+");"#).unwrap(), "a+b+c\n");
        assert_eq!(ruli(r#"presu "ĉu ŝi".trovi("ŝi");"#).unwrap(), "3\n");
        assert_eq!(eraro_de(r#"estu t = "abc"; t[0] = "x";"#), "Tekstoj ne ŝanĝeblas; kreu novan tekston (ekz. per '+' aŭ '[a..b]')");
        assert_eq!(eraro_de(r#"presu "abc"[5];"#), "Indekso 5 estas ekster la limoj (longo 3)");
    }

    #[test]
    fn metodo_sen_krampoj() {
        assert_eq!(eraro_de("estu l = [1];\npresu l.forpreni;"), "'forpreni' estas metodo; voku ĝin per '.forpreni(...)'");
        // y la lista NO perdió su elemento al averiguarlo
        assert_eq!(ruli("estu l = [1];\nestu x = 0;\nse vera { }\npresu l;").unwrap(), "[1]\n");
    }

    // ---------- elekto y kongruu ----------

    const FORMOJ: &str = r#"
        elekto Formo { Cirklo(reelo), Rektangulo(reelo, reelo), Punkto }
        funkcio areo(f: Formo): reelo {
            kongruu f {
                Formo.Cirklo(r) => { redonu 3.0 * r * r; }
                Formo.Rektangulo(l, a) => { redonu l * a; }
                Formo.Punkto => { redonu 0.0; }
            }
        }
    "#;

    #[test]
    fn elekto_kaj_kongruu() {
        let p = format!(
            "{FORMOJ}\n{}",
            r#"
            presu areo(Formo.Cirklo(2));
            presu areo(Formo.Rektangulo(3, 4));
            presu areo(Formo.Punkto);
            estu f = Formo.Rektangulo(1, 2);
            presu f;
            presu tipo(f);
            presu f == Formo.Rektangulo(1.0, 2.0);
            presu Formo.Punkto == Formo.Punkto;
            "#
        );
        assert_eq!(ruli(&p).unwrap(), "12.0\n12.0\n0.0\nFormo.Rektangulo(1.0, 2.0)\nFormo\nvera\nvera\n");
    }

    #[test]
    fn kongruu_kun_valoroj() {
        let p = r#"
            funkcio nomo(n: entjero): teksto {
                kongruu n {
                    1 => { redonu "unu"; }
                    2 => { redonu "du"; }
                    alie => { redonu "multe"; }
                }
            }
            presu nomo(1);
            presu nomo(2);
            presu nomo(9);
            kongruu "b" { "a" => { presu "A"; } "b" => { presu "B"; } alie => { } }
        "#;
        assert_eq!(ruli(p).unwrap(), "unu\ndu\nmulte\nB\n");
    }

    #[test]
    fn elektaj_eraroj() {
        // falta un caso y no hay `alie`: error ANTES de ejecutar
        let p = "elekto K { Ruĝa, Verda, Blua }\npresu 1;\nkongruu K.Ruĝa { K.Ruĝa => { } }";
        assert_eq!(eraro_de(p), "'kongruu' ne kovras ĉiujn variantojn de 'K': mankas Verda, Blua. Aldonu ilin aŭ 'alie'");
        assert_eq!(eraro_de("elekto K { A }\nestu k = K.B;"), "La elekto 'K' ne havas varianton 'B' (ĝi havas: A)");
        assert_eq!(eraro_de("elekto K { A(entjero) }\nestu k = K.A;"), "'K.A' bezonas 1 datumo(j)n: K.A(entjero)");
        assert_eq!(eraro_de("elekto K { A }\nestu k = K.A();"), "'K.A' ne havas datumojn; skribu ĝin sen '()'");
        assert_eq!(eraro_de("elekto K { A(entjero) }\nestu k = K.A(\"x\");"), "Datumo de 'K.A' devas esti de tipo entjero, sed ricevis valoron de tipo teksto");
        assert_eq!(
            eraro_de("elekto K { A(entjero) }\nkongruu K.A(1) { K.A(x, y) => { } }"),
            "'K.A' havas 1 datumo(j)n, sed la ŝablono donas 2 nomo(j)n"
        );
        assert_eq!(eraro_de("kongruu 5 { 1 => { } }"), "Neniu kazo de 'kongruu' kongruas kun la valoro 5; aldonu 'alie'");
        assert_eq!(eraro_de("elekto K { A }\nestu x: K = 5;"), "La variablo 'x' devas esti de tipo K, sed ricevis valoron de tipo entjero");
    }

    /// `_` ignora un dato; los nombres del caso solo existen dentro del caso.
    #[test]
    fn kongruu_ligoj() {
        let p = "elekto P { Punkto(entjero, entjero) }\nkongruu P.Punkto(3, 4) { P.Punkto(_, y) => { presu y; } }";
        assert_eq!(ruli(p).unwrap(), "4\n");
    }

    /// Elektos dentro de colecciones, y como claves.
    #[test]
    fn elektoj_en_kolektoj() {
        let p = r#"
            elekto Koloro { Ruĝa, Verda }
            estu nombroj = {Koloro.Ruĝa: 2};
            nombroj[Koloro.Verda] = 5;
            presu nombroj;
            estu l: listo<Koloro> = [Koloro.Ruĝa];
            presu l;
        "#;
        assert_eq!(ruli(p).unwrap(), "{Koloro.Ruĝa: 2, Koloro.Verda: 5}\n[Koloro.Ruĝa]\n");
    }

    /// Objetos dentro de colecciones y colecciones como campos.
    #[test]
    fn objektoj_kaj_kolektoj() {
        let p = r#"
            klaso Klaso {
                lernantoj: listo<teksto>;
                funkcio aldoni(nomo: teksto) { mem.lernantoj.aldoni(nomo); }
            }
            estu k = nova Klaso();
            k.aldoni("Ana");
            k.aldoni("Bo");
            presu k.lernantoj;
            presu k;
            presu [k][0].lernantoj[1];
        "#;
        assert_eq!(ruli(p).unwrap(), "[\"Ana\", \"Bo\"]\nKlaso { lernantoj: [\"Ana\", \"Bo\"] }\nBo\n");
    }

    // ---------- haltu y daŭrigu ----------

    #[test]
    fn haltu_kaj_daŭrigu() {
        let p = r#"
            // haltu en dum
            estu i = 0;
            dum vera {
                i = i + 1;
                se i == 3 { haltu; }
            }
            presu i;

            // daŭrigu en por: solo los pares
            por n en 1..=6 {
                se n % 2 == 1 { daŭrigu; }
                presu n;
            }

            // haltu en por: buscar el primero que empieza con B
            estu trovita = "";
            por nomo en ["Ana", "Bo", "Ĉe"] {
                se nomo.komenciĝas_per("B") {
                    trovita = nomo;
                    haltu;
                }
            }
            presu trovita;
        "#;
        assert_eq!(ruli(p).unwrap(), "3\n2\n4\n6\nBo\n");
    }

    /// `haltu` corta solo el ciclo más cercano, no el de afuera.
    #[test]
    fn haltu_en_nestitaj_cikloj() {
        let p = r#"
            por i en 0..3 {
                por j en 0..3 {
                    se j == 1 { haltu; }
                    presu i + "," + j;
                }
            }
        "#;
        assert_eq!(ruli(p).unwrap(), "0,0
1,0
2,0
");
    }

    /// `daŭrigu` en un `dum` vuelve a evaluar la condición (no se queda colgado).
    #[test]
    fn daŭrigu_en_dum() {
        let p = "estu i = 0;
estu s = 0;
dum i < 5 { i = i + 1; se i == 2 { daŭrigu; } s = s + i; }
presu s;";
        assert_eq!(ruli(p).unwrap(), "13
");
    }

    /// `redonu` dentro de un ciclo sigue saliendo de la función entera.
    #[test]
    fn redonu_tra_cikloj() {
        let p = "funkcio f(): entjero { por i en 0..10 { dum vera { redonu i + 100; } } redonu 0; }
presu f();";
        assert_eq!(ruli(p).unwrap(), "100
");
    }

    /// Las variables del bloque se limpian también al salir con haltu.
    #[test]
    fn haltu_purigas_medion() {
        assert_eq!(eraro_de("dum vera { estu interna = 1; haltu; }
presu interna;"), "Nedeklarita variablo 'interna'");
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
