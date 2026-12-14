// kolektoj.rs — Todo lo que se puede HACER con colecciones y textos:
// indexar (`l[0]`), recorrer (`por x en l`), preguntar si contienen algo
// (`x en l`), medir (`longo(l)`) y sus métodos (`l.aldoni(4)`).
//
// "kolektoj" significa "colecciones".
//
// Métodos por tipo (en esperanto, con su significado):
//
// listo:   longo, malplena (¿vacía?), aldoni (agregar al final), enmeti (insertar),
//          forigi (quitar por índice), forpreni (sacar el último), unua (primero),
//          lasta (último), enhavas (contiene), trovi (buscar índice), renversi (invertir),
//          ordigi (ordenar), kunigi (unir en texto), kopio (copia), purigi (vaciar)
// teksto:  longo, malplena, majuskloj (MAYÚSCULAS), minuskloj (minúsculas), enhavas,
//          trovi, dividi (partir), anstataŭigi (reemplazar), komenciĝas_per (empieza con),
//          finiĝas_per (termina con), senspacigi (quitar espacios de los bordes)
// vortaro: longo, malplena, havas (tiene la clave), akiri (obtener con valor por defecto),
//          forigi, ŝlosiloj (claves), valoroj (valores), eroj (pares), purigi
// aro:     longo, malplena, aldoni, forigi, enhavas, unio (unión),
//          komunaĵo (intersección), diferenco (diferencia), purigi
// stako:   longo, malplena, puŝi (apilar), forpreni (desapilar), supro (ver el de arriba)
// vico:    longo, malplena, envicigi (encolar), elvicigi (desencolar), unua (ver el primero)
// opo:     longo
// intervalo: longo, enhavas

use crate::ast::Tipo;
use crate::eraro::Eraro;
use crate::valoro::{AroDatumoj, Sekvenco, VortaroDatumoj, Valoro, Ŝlosilo, ŝlosilo_estas_de_tipo};
use std::cell::RefCell;
use std::rc::Rc;

type Rezulto<T> = Result<T, Eraro>;

/// Atajo para crear un error.
fn eraro<T>(linio: usize, mesaĝo: impl Into<String>) -> Rezulto<T> {
    Err(Eraro::nova(linio, mesaĝo))
}

// ---------- Elementos con tipo ----------

/// Si la colección tiene un tipo de elemento, chequea (y convierte) el valor nuevo.
/// `kie` describe adónde va, para el mensaje de error.
pub fn kontroli_eron(valoro: Valoro, tipo: &Option<Tipo>, kie: &str, linio: usize) -> Rezulto<Valoro> {
    let Some(t) = tipo else { return Ok(valoro) };
    let tipo_nomo = valoro.tipo_nomo();
    valoro.konverti_al(t).ok_or_else(|| {
        Eraro::nova(linio, format!("{kie} akceptas nur {t}, sed ricevis valoron de tipo {tipo_nomo}"))
    })
}

/// Convierte un valor en clave de diccionario / elemento de conjunto, o da un error claro.
pub fn ŝlosilo_de(valoro: &Valoro, kie: &str, linio: usize) -> Rezulto<Ŝlosilo> {
    valoro.kiel_ŝlosilo().ok_or_else(|| {
        Eraro::nova(
            linio,
            format!(
                "{} ne povas esti {kie}; uzu entjeron, tekston, bulean aŭ opon de tiuj",
                valoro.tipo_nomo()
            ),
        )
    })
}

/// Agrega un elemento a un conjunto, chequeando su tipo si tiene uno.
fn aldoni_al_aro(a: &Rc<RefCell<AroDatumoj>>, valoro: &Valoro, linio: usize) -> Rezulto<bool> {
    let ŝlosilo = ŝlosilo_de(valoro, "ero de aro", linio)?;
    if let Some(t) = &a.borrow().tipo {
        if !ŝlosilo_estas_de_tipo(&ŝlosilo, t) {
            return eraro(linio, format!("Tiu aro akceptas nur {t}, sed ricevis valoron de tipo {}", valoro.tipo_nomo()));
        }
    }
    Ok(a.borrow_mut().aldoni(ŝlosilo))
}

/// Pone `ŝlosilo: valoro` en un diccionario, chequeando tipos si los tiene.
pub fn meti_en_vortaron(v: &Rc<RefCell<VortaroDatumoj>>, ŝlosilo: &Valoro, valoro: Valoro, linio: usize) -> Rezulto<()> {
    let k = ŝlosilo_de(ŝlosilo, "ŝlosilo de vortaro", linio)?;
    let tipo = v.borrow().tipo.clone();
    let valoro = match &tipo {
        Some((kt, vt)) => {
            if !ŝlosilo_estas_de_tipo(&k, kt) {
                return eraro(
                    linio,
                    format!("La ŝlosiloj de tiu vortaro estas {kt}, sed ricevis {}", ŝlosilo.tipo_nomo()),
                );
            }
            kontroli_eron(valoro, &Some(vt.clone()), "Tiu vortaro", linio)?
        }
        None => valoro,
    };
    v.borrow_mut().meti(k, valoro);
    Ok(())
}

// ---------- Índices ----------

/// Convierte un índice de gdm en posición real.
/// Los negativos cuentan desde el final: -1 es el último.
fn pozicio(indekso: i64, longo: usize, linio: usize) -> Rezulto<usize> {
    let p = if indekso < 0 { longo as i64 + indekso } else { indekso };
    if p < 0 || p >= longo as i64 {
        // "ekster la limoj" = "fuera de los límites"
        return eraro(linio, format!("Indekso {indekso} estas ekster la limoj (longo {longo})"));
    }
    Ok(p as usize)
}

/// Convierte un rango en `inicio..fin` real para cortar. Se ajusta a los
/// bordes como en Python: "abc"[1..100] es "bc", no un error.
fn tranĉo(a: i64, b: i64, longo: usize) -> (usize, usize) {
    let n = longo as i64;
    let ĝustigi = |x: i64| -> usize { (if x < 0 { n + x } else { x }).clamp(0, n) as usize };
    let (a, b) = (ĝustigi(a), ĝustigi(b));
    (a, b.max(a))
}

/// `kolekto[indekso]`
pub fn indeksi(kolekto: &Valoro, indekso: &Valoro, linio: usize) -> Rezulto<Valoro> {
    match (kolekto, indekso) {
        (Valoro::Listo(l), Valoro::Entjero(i)) => {
            let l = l.borrow();
            Ok(l.eroj[pozicio(*i, l.eroj.len(), linio)?].clone())
        }
        // Un rango como índice devuelve una parte: l[1..3]
        (Valoro::Listo(l), Valoro::Intervalo(a, b)) => {
            let l = l.borrow();
            let (a, b) = tranĉo(*a, *b, l.eroj.len());
            let nova = Sekvenco::nova(l.eroj.range(a..b).cloned());
            nova.borrow_mut().tipo = l.tipo.clone();
            Ok(Valoro::Listo(nova))
        }
        // Los textos se indexan por LETRA, no por byte: "ĉu"[0] es "ĉ".
        (Valoro::Teksto(t), Valoro::Entjero(i)) => {
            let literoj: Vec<char> = t.chars().collect();
            Ok(Valoro::Teksto(literoj[pozicio(*i, literoj.len(), linio)?].to_string()))
        }
        (Valoro::Teksto(t), Valoro::Intervalo(a, b)) => {
            let literoj: Vec<char> = t.chars().collect();
            let (a, b) = tranĉo(*a, *b, literoj.len());
            Ok(Valoro::Teksto(literoj[a..b].iter().collect()))
        }
        (Valoro::Opo(eroj), Valoro::Entjero(i)) => Ok(eroj[pozicio(*i, eroj.len(), linio)?].clone()),
        (Valoro::Vortaro(v), k) => {
            let ŝlosilo = ŝlosilo_de(k, "ŝlosilo de vortaro", linio)?;
            match v.borrow().valoroj.get(&ŝlosilo) {
                Some(val) => Ok(val.clone()),
                None => eraro(
                    linio,
                    format!("La ŝlosilo {} ne ekzistas en la vortaro; uzu '.havas()' aŭ '.akiri(ŝlosilo, defaŭlto)'", montri_en_mesaĝo(k)),
                ),
            }
        }
        (Valoro::Stako(_), _) => eraro(linio, "Stakoj ne havas indeksojn; uzu '.supro()' por vidi la supran eron"),
        (Valoro::Vico(_), _) => eraro(linio, "Vicoj ne havas indeksojn; uzu '.unua()' por vidi la unuan eron"),
        (Valoro::Aro(_), _) => eraro(linio, "Aroj ne havas ordon nek indeksojn; uzu 'en' aŭ 'por'"),
        (Valoro::Listo(_) | Valoro::Teksto(_) | Valoro::Opo(_), i) => {
            eraro(linio, format!("Indekso devas esti entjero aŭ intervalo, sed estas {}", i.tipo_nomo()))
        }
        (alia, _) => eraro(linio, format!("Ne eblas indeksi {} per '[]'", alia.tipo_nomo())),
    }
}

/// `kolekto[indekso] = valoro;`
pub fn agordi_indekson(kolekto: &Valoro, indekso: &Valoro, valoro: Valoro, linio: usize) -> Rezulto<()> {
    match (kolekto, indekso) {
        (Valoro::Listo(l), Valoro::Entjero(i)) => {
            let tipo = l.borrow().tipo.clone();
            let valoro = kontroli_eron(valoro, &tipo, "Tiu listo", linio)?;
            let mut l = l.borrow_mut();
            let p = pozicio(*i, l.eroj.len(), linio)?;
            l.eroj[p] = valoro;
            Ok(())
        }
        (Valoro::Vortaro(v), k) => meti_en_vortaron(v, k, valoro, linio),
        (Valoro::Listo(_), i) => eraro(linio, format!("Indekso devas esti entjero, sed estas {}", i.tipo_nomo())),
        // "ne ŝanĝeblas" = "no se puede cambiar"
        (Valoro::Teksto(_), _) => eraro(linio, "Tekstoj ne ŝanĝeblas; kreu novan tekston (ekz. per '+' aŭ '[a..b]')"),
        (Valoro::Opo(_), _) => eraro(linio, "Opoj ne ŝanĝeblas; kreu novan opon"),
        (alia, _) => eraro(linio, format!("Ne eblas ŝanĝi {} per '[]'", alia.tipo_nomo())),
    }
}

// ---------- Recorrer, contener, medir ----------

/// Los elementos para `por`, como pares (posición o clave, elemento).
/// Se copia la lista de elementos antes de recorrer: así modificar la
/// colección DENTRO del `por` no rompe el ciclo.
pub fn eroj_por_iteri(kolekto: &Valoro, linio: usize) -> Rezulto<Vec<(Valoro, Valoro)>> {
    let numeritaj = |eroj: Vec<Valoro>| -> Vec<(Valoro, Valoro)> {
        eroj.into_iter().enumerate().map(|(i, e)| (Valoro::Entjero(i as i64), e)).collect()
    };
    Ok(match kolekto {
        Valoro::Listo(s) | Valoro::Stako(s) | Valoro::Vico(s) => numeritaj(s.borrow().eroj.iter().cloned().collect()),
        Valoro::Opo(eroj) => numeritaj(eroj.to_vec()),
        Valoro::Teksto(t) => numeritaj(t.chars().map(|c| Valoro::Teksto(c.to_string())).collect()),
        Valoro::Aro(a) => numeritaj(a.borrow().eroj.iter().map(|e| e.al_valoro()).collect()),
        Valoro::Intervalo(a, b) => numeritaj((*a..*b).map(Valoro::Entjero).collect()),
        // En un diccionario: (clave, valor).
        Valoro::Vortaro(v) => {
            let v = v.borrow();
            v.ŝlosiloj.iter().map(|k| (k.al_valoro(), v.valoroj[k].clone())).collect()
        }
        alia => return eraro(linio, format!("Ne eblas trairi {} per 'por'", alia.tipo_nomo())),
    })
}

/// `ero en kolekto`
pub fn enhavas(kolekto: &Valoro, ero: &Valoro, linio: usize) -> Rezulto<bool> {
    let egalas = |a: &Valoro, b: &Valoro| match (a.kiel_nombro(), b.kiel_nombro()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    };
    Ok(match kolekto {
        Valoro::Listo(s) | Valoro::Stako(s) | Valoro::Vico(s) => s.borrow().eroj.iter().any(|e| egalas(e, ero)),
        Valoro::Opo(eroj) => eroj.iter().any(|e| egalas(e, ero)),
        // En un texto: ¿aparece ese pedazo de texto?
        Valoro::Teksto(t) => match ero {
            Valoro::Teksto(parto) => t.contains(parto.as_str()),
            alia => return eraro(linio, format!("'en' kun teksto bezonas tekston maldekstre, sed ricevis {}", alia.tipo_nomo())),
        },
        // En un diccionario: ¿es una de las CLAVES?
        Valoro::Vortaro(v) => ero.kiel_ŝlosilo().is_some_and(|k| v.borrow().valoroj.contains_key(&k)),
        Valoro::Aro(a) => ero.kiel_ŝlosilo().is_some_and(|k| a.borrow().ĉeestas.contains(&k)),
        Valoro::Intervalo(a, b) => matches!(ero, Valoro::Entjero(n) if a <= n && n < b),
        alia => return eraro(linio, format!("Ne eblas uzi 'en' kun {}", alia.tipo_nomo())),
    })
}

/// `longo(x)`: cantidad de elementos, o de letras en un texto.
pub fn longo(v: &Valoro, linio: usize) -> Rezulto<i64> {
    Ok(match v {
        // Se cuentan letras, no bytes: longo("ĉu") es 2, aunque "ĉ" ocupe 2 bytes.
        Valoro::Teksto(t) => t.chars().count() as i64,
        Valoro::Listo(s) | Valoro::Stako(s) | Valoro::Vico(s) => s.borrow().eroj.len() as i64,
        Valoro::Vortaro(d) => d.borrow().ŝlosiloj.len() as i64,
        Valoro::Aro(a) => a.borrow().eroj.len() as i64,
        Valoro::Opo(eroj) => eroj.len() as i64,
        Valoro::Intervalo(a, b) => (b - a).max(0),
        alia => return eraro(linio, format!("'longo' ne funkcias kun {}", alia.tipo_nomo())),
    })
}

/// Crea una colección a partir de cualquier cosa recorrible:
/// `listo("abc")`, `aro([1, 2, 2])`, `stako(0..3)`...
/// Sin argumento, la crea vacía.
pub fn krei(speco: &str, fonto: Option<&Valoro>, linio: usize) -> Rezulto<Valoro> {
    let eroj: Vec<Valoro> = match fonto {
        Some(f) => eroj_por_iteri(f, linio)?
            .into_iter()
            // De un diccionario se toman las claves; de lo demás, los elementos.
            .map(|(k, e)| if matches!(f, Valoro::Vortaro(_)) { k } else { e })
            .collect(),
        None => Vec::new(),
    };
    Ok(match speco {
        "listo" => Valoro::Listo(Sekvenco::nova(eroj)),
        "stako" => Valoro::Stako(Sekvenco::nova(eroj)),
        "vico" => Valoro::Vico(Sekvenco::nova(eroj)),
        "aro" => {
            let a = AroDatumoj::nova();
            for e in &eroj {
                aldoni_al_aro(&a, e, linio)?;
            }
            Valoro::Aro(a)
        }
        _ => unreachable!("nekonata speco de kolekto"),
    })
}

/// Texto de un valor para meterlo en un mensaje de error: los textos con comillas.
fn montri_en_mesaĝo(v: &Valoro) -> String {
    match v {
        Valoro::Teksto(t) => format!("{t:?}"),
        alia => alia.to_string(),
    }
}

// ---------- Métodos ----------

/// Nombres de los métodos de cada tipo. Sirve para dar un buen mensaje si
/// alguien escribe `l.longo` sin paréntesis, SIN llamar al método (llamar
/// a `forpreni` para averiguarlo sacaría un elemento).
pub fn havas_metodon(objekto: &Valoro, metodo: &str) -> bool {
    let metodoj: &[&str] = match objekto {
        Valoro::Listo(_) => &[
            "aldoni", "enmeti", "forigi", "forpreni", "unua", "lasta", "enhavas", "trovi",
            "renversi", "ordigi", "kunigi", "kopio", "purigi",
        ],
        Valoro::Teksto(_) => &[
            "majuskloj", "minuskloj", "senspacigi", "enhavas", "komenciĝas_per", "finiĝas_per",
            "trovi", "anstataŭigi", "dividi",
        ],
        Valoro::Vortaro(_) => &["havas", "akiri", "forigi", "ŝlosiloj", "valoroj", "eroj", "purigi"],
        Valoro::Aro(_) => &["aldoni", "forigi", "enhavas", "unio", "komunaĵo", "diferenco", "purigi"],
        Valoro::Stako(_) => &["puŝi", "forpreni", "supro"],
        Valoro::Vico(_) => &["envicigi", "elvicigi", "unua"],
        Valoro::Intervalo(..) => &["enhavas"],
        _ => &[],
    };
    metodoj.contains(&metodo) || ((metodo == "longo" || metodo == "malplena") && longo(objekto, 0).is_ok())
}

/// Llama a un método de una colección o de un texto.
pub fn voki_metodon(objekto: &Valoro, metodo: &str, args: Vec<Valoro>, linio: usize) -> Rezulto<Valoro> {
    // Chequeo de cantidad de argumentos, común a todos los métodos.
    let bezonas = |n: usize| -> Rezulto<()> {
        if args.len() != n {
            let vorto = if n == 1 { "argumenton" } else { "argumentojn" };
            return eraro(linio, format!("'.{metodo}()' atendas {n} {vorto}, sed ricevis {}", args.len()));
        }
        Ok(())
    };
    let nek_metodo = || -> Rezulto<Valoro> {
        eraro(linio, format!("{} ne havas metodon '{metodo}'", objekto.tipo_nomo()))
    };

    // Métodos que tienen TODAS las colecciones y los textos.
    if metodo == "longo" || metodo == "malplena" {
        if longo(objekto, linio).is_ok() {
            bezonas(0)?;
            let n = longo(objekto, linio)?;
            return Ok(if metodo == "longo" { Valoro::Entjero(n) } else { Valoro::Bulea(n == 0) });
        }
    }

    match objekto {
        // ----- listo -----
        Valoro::Listo(l) => match metodo {
            "aldoni" => {
                bezonas(1)?;
                let tipo = l.borrow().tipo.clone();
                let v = kontroli_eron(args[0].clone(), &tipo, "Tiu listo", linio)?;
                l.borrow_mut().eroj.push_back(v);
                Ok(Valoro::Nenio)
            }
            "enmeti" => {
                bezonas(2)?;
                let Valoro::Entjero(i) = args[0] else {
                    return eraro(linio, "La unua argumento de '.enmeti()' devas esti entjero (la pozicio)");
                };
                let tipo = l.borrow().tipo.clone();
                let v = kontroli_eron(args[1].clone(), &tipo, "Tiu listo", linio)?;
                let mut l = l.borrow_mut();
                // Se puede insertar también justo al final (posición == longo).
                let n = l.eroj.len();
                let p = if i == n as i64 { n } else { pozicio(i, n, linio)? };
                l.eroj.insert(p, v);
                Ok(Valoro::Nenio)
            }
            "forigi" => {
                bezonas(1)?;
                let Valoro::Entjero(i) = args[0] else {
                    return eraro(linio, "'.forigi()' de listo atendas pozicion (entjero)");
                };
                let mut l = l.borrow_mut();
                let p = pozicio(i, l.eroj.len(), linio)?;
                Ok(l.eroj.remove(p).expect("pozicio jam kontrolita"))
            }
            "forpreni" => {
                bezonas(0)?;
                l.borrow_mut().eroj.pop_back().ok_or_else(|| Eraro::nova(linio, "La listo estas malplena"))
            }
            "unua" | "lasta" => {
                bezonas(0)?;
                let l = l.borrow();
                let e = if metodo == "unua" { l.eroj.front() } else { l.eroj.back() };
                e.cloned().ok_or_else(|| Eraro::nova(linio, "La listo estas malplena"))
            }
            "enhavas" => {
                bezonas(1)?;
                Ok(Valoro::Bulea(enhavas(objekto, &args[0], linio)?))
            }
            "trovi" => {
                bezonas(1)?;
                let l = l.borrow();
                let i = l.eroj.iter().position(|e| e == &args[0]).map_or(-1, |i| i as i64);
                Ok(Valoro::Entjero(i))
            }
            "renversi" => {
                bezonas(0)?;
                l.borrow_mut().eroj.make_contiguous().reverse();
                Ok(Valoro::Nenio)
            }
            "ordigi" => {
                bezonas(0)?;
                // Primero se copia, se ordena la copia, y recién después se
                // reemplaza: así nunca se toma la lista dos veces a la vez.
                let mut eroj: Vec<Valoro> = l.borrow().eroj.iter().cloned().collect();
                let ordigitaj = ordigi(&mut eroj, linio)?;
                l.borrow_mut().eroj = ordigitaj.into();
                Ok(Valoro::Nenio)
            }
            "kunigi" => {
                bezonas(1)?;
                let Valoro::Teksto(apartigilo) = &args[0] else {
                    return eraro(linio, "'.kunigi()' atendas tekston (ekz. \", \")");
                };
                let partoj: Vec<String> = l.borrow().eroj.iter().map(|e| e.to_string()).collect();
                Ok(Valoro::Teksto(partoj.join(apartigilo)))
            }
            "kopio" => {
                bezonas(0)?;
                let l = l.borrow();
                let nova = Sekvenco::nova(l.eroj.iter().cloned());
                nova.borrow_mut().tipo = l.tipo.clone();
                Ok(Valoro::Listo(nova))
            }
            "purigi" => {
                bezonas(0)?;
                l.borrow_mut().eroj.clear();
                Ok(Valoro::Nenio)
            }
            _ => nek_metodo(),
        },

        // ----- teksto -----
        Valoro::Teksto(t) => {
            let teksta_arg = |i: usize| -> Rezulto<&str> {
                match &args[i] {
                    Valoro::Teksto(s) => Ok(s.as_str()),
                    alia => eraro(linio, format!("'.{metodo}()' atendas tekston, sed ricevis {}", alia.tipo_nomo())),
                }
            };
            match metodo {
                "majuskloj" => { bezonas(0)?; Ok(Valoro::Teksto(t.to_uppercase())) }
                "minuskloj" => { bezonas(0)?; Ok(Valoro::Teksto(t.to_lowercase())) }
                "senspacigi" => { bezonas(0)?; Ok(Valoro::Teksto(t.trim().to_string())) }
                "enhavas" => { bezonas(1)?; Ok(Valoro::Bulea(t.contains(teksta_arg(0)?))) }
                "komenciĝas_per" => { bezonas(1)?; Ok(Valoro::Bulea(t.starts_with(teksta_arg(0)?))) }
                "finiĝas_per" => { bezonas(1)?; Ok(Valoro::Bulea(t.ends_with(teksta_arg(0)?))) }
                "trovi" => {
                    bezonas(1)?;
                    // Posición en LETRAS, no en bytes, igual que los índices.
                    let i = t.find(teksta_arg(0)?).map_or(-1, |b| t[..b].chars().count() as i64);
                    Ok(Valoro::Entjero(i))
                }
                "anstataŭigi" => {
                    bezonas(2)?;
                    Ok(Valoro::Teksto(t.replace(teksta_arg(0)?, teksta_arg(1)?)))
                }
                "dividi" => {
                    bezonas(1)?;
                    let apartigilo = teksta_arg(0)?;
                    let partoj: Vec<Valoro> = if apartigilo.is_empty() {
                        t.chars().map(|c| Valoro::Teksto(c.to_string())).collect()
                    } else {
                        t.split(apartigilo).map(|p| Valoro::Teksto(p.to_string())).collect()
                    };
                    let l = Sekvenco::nova(partoj);
                    l.borrow_mut().tipo = Some(Tipo::Teksto);
                    Ok(Valoro::Listo(l))
                }
                _ => nek_metodo(),
            }
        }

        // ----- vortaro -----
        Valoro::Vortaro(v) => match metodo {
            "havas" => {
                bezonas(1)?;
                Ok(Valoro::Bulea(enhavas(objekto, &args[0], linio)?))
            }
            "akiri" => {
                bezonas(2)?;
                let k = ŝlosilo_de(&args[0], "ŝlosilo de vortaro", linio)?;
                Ok(v.borrow().valoroj.get(&k).cloned().unwrap_or_else(|| args[1].clone()))
            }
            "forigi" => {
                bezonas(1)?;
                let k = ŝlosilo_de(&args[0], "ŝlosilo de vortaro", linio)?;
                v.borrow_mut().forigi(&k).ok_or_else(|| {
                    Eraro::nova(linio, format!("La ŝlosilo {} ne ekzistas en la vortaro", montri_en_mesaĝo(&args[0])))
                })
            }
            "ŝlosiloj" | "valoroj" | "eroj" => {
                bezonas(0)?;
                let v = v.borrow();
                let eroj: Vec<Valoro> = v
                    .ŝlosiloj
                    .iter()
                    .map(|k| match metodo {
                        "ŝlosiloj" => k.al_valoro(),
                        "valoroj" => v.valoroj[k].clone(),
                        _ => Valoro::Opo(Rc::new(vec![k.al_valoro(), v.valoroj[k].clone()])),
                    })
                    .collect();
                Ok(Valoro::Listo(Sekvenco::nova(eroj)))
            }
            "purigi" => {
                bezonas(0)?;
                let mut v = v.borrow_mut();
                v.ŝlosiloj.clear();
                v.valoroj.clear();
                Ok(Valoro::Nenio)
            }
            _ => nek_metodo(),
        },

        // ----- aro -----
        Valoro::Aro(a) => match metodo {
            "aldoni" => {
                bezonas(1)?;
                Ok(Valoro::Bulea(aldoni_al_aro(a, &args[0], linio)?))
            }
            "forigi" => {
                bezonas(1)?;
                let k = ŝlosilo_de(&args[0], "ero de aro", linio)?;
                Ok(Valoro::Bulea(a.borrow_mut().forigi(&k)))
            }
            "enhavas" => {
                bezonas(1)?;
                Ok(Valoro::Bulea(enhavas(objekto, &args[0], linio)?))
            }
            "unio" | "komunaĵo" | "diferenco" => {
                bezonas(1)?;
                let Valoro::Aro(b) = &args[0] else {
                    return eraro(linio, format!("'.{metodo}()' atendas alian aron, sed ricevis {}", args[0].tipo_nomo()));
                };
                let (a, b) = (a.borrow(), b.borrow());
                let rezulto = AroDatumoj::nova();
                {
                    let mut r = rezulto.borrow_mut();
                    match metodo {
                        "unio" => a.eroj.iter().chain(&b.eroj).for_each(|e| { r.aldoni(e.clone()); }),
                        "komunaĵo" => a.eroj.iter().filter(|e| b.ĉeestas.contains(*e)).for_each(|e| { r.aldoni(e.clone()); }),
                        _ => a.eroj.iter().filter(|e| !b.ĉeestas.contains(*e)).for_each(|e| { r.aldoni(e.clone()); }),
                    }
                }
                Ok(Valoro::Aro(rezulto))
            }
            "purigi" => {
                bezonas(0)?;
                let mut a = a.borrow_mut();
                a.eroj.clear();
                a.ĉeestas.clear();
                Ok(Valoro::Nenio)
            }
            _ => nek_metodo(),
        },

        // ----- stako (pila): entra y sale por ARRIBA -----
        Valoro::Stako(s) => match metodo {
            "puŝi" => {
                bezonas(1)?;
                let tipo = s.borrow().tipo.clone();
                let v = kontroli_eron(args[0].clone(), &tipo, "Tiu stako", linio)?;
                s.borrow_mut().eroj.push_back(v);
                Ok(Valoro::Nenio)
            }
            "forpreni" => {
                bezonas(0)?;
                s.borrow_mut().eroj.pop_back().ok_or_else(|| Eraro::nova(linio, "La stako estas malplena"))
            }
            "supro" => {
                bezonas(0)?;
                s.borrow().eroj.back().cloned().ok_or_else(|| Eraro::nova(linio, "La stako estas malplena"))
            }
            _ => nek_metodo(),
        },

        // ----- vico (cola): entra por ATRÁS, sale por ADELANTE -----
        Valoro::Vico(v) => match metodo {
            "envicigi" => {
                bezonas(1)?;
                let tipo = v.borrow().tipo.clone();
                let e = kontroli_eron(args[0].clone(), &tipo, "Tiu vico", linio)?;
                v.borrow_mut().eroj.push_back(e);
                Ok(Valoro::Nenio)
            }
            "elvicigi" => {
                bezonas(0)?;
                v.borrow_mut().eroj.pop_front().ok_or_else(|| Eraro::nova(linio, "La vico estas malplena"))
            }
            "unua" => {
                bezonas(0)?;
                v.borrow().eroj.front().cloned().ok_or_else(|| Eraro::nova(linio, "La vico estas malplena"))
            }
            _ => nek_metodo(),
        },

        Valoro::Intervalo(..) if metodo == "enhavas" => {
            bezonas(1)?;
            Ok(Valoro::Bulea(enhavas(objekto, &args[0], linio)?))
        }

        _ => nek_metodo(),
    }
}

/// Ordena: todos números o todos textos. Mezclar no tiene un orden con sentido.
fn ordigi(eroj: &mut [Valoro], linio: usize) -> Rezulto<Vec<Valoro>> {
    let ĉiuj_nombroj = eroj.iter().all(|e| e.kiel_nombro().is_some());
    let ĉiuj_tekstoj = eroj.iter().all(|e| matches!(e, Valoro::Teksto(_)));
    if ĉiuj_nombroj {
        eroj.sort_by(|a, b| a.kiel_nombro().unwrap().total_cmp(&b.kiel_nombro().unwrap()));
    } else if ĉiuj_tekstoj {
        eroj.sort_by(|a, b| match (a, b) {
            (Valoro::Teksto(x), Valoro::Teksto(y)) => x.cmp(y),
            _ => unreachable!(),
        });
    } else {
        return eraro(linio, "'.ordigi()' bezonas nur nombrojn aŭ nur tekstojn");
    }
    Ok(eroj.to_vec())
}
