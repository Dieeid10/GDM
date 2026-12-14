# gdm

**Un lenguaje de programación escrito en esperanto.** *Por homoj, de homoj.*

gdm es un lenguaje interpretado, con tipos opcionales, clases, interfaces, colecciones y *pattern matching*. Sus palabras clave están en esperanto, el idioma internacional creado para que cualquier persona pueda aprenderlo rápido y en igualdad de condiciones. El intérprete está escrito en Rust, sin dependencias externas.

```gdm
funkcio saluti(nomo: teksto) {
    presu "Saluton, " + nomo + "!";
}

por nomo en ["mondo", "Diego", "Esperanto"] {
    saluti(nomo);
}
```

```text
Saluton, mondo!
Saluton, Diego!
Saluton, Esperanto!
```

---

## Índice

1. [¿Por qué esperanto?](#por-qué-esperanto)
2. [Instalación](#instalación)
3. [Uso](#uso)
4. [Manual del lenguaje](#manual-del-lenguaje)
   - [Comentarios y sistema X](#comentarios-y-sistema-x)
   - [Tipos de datos](#tipos-de-datos)
   - [Variables](#variables)
   - [Operadores](#operadores)
   - [Condicionales](#condicionales)
   - [Ciclos](#ciclos)
   - [Funciones](#funciones)
   - [Clases y objetos](#clases-y-objetos)
   - [Herencia](#herencia)
   - [Interfaces](#interfaces)
   - [Colecciones](#colecciones)
   - [Textos](#textos)
   - [Enums y kongruu](#enums-y-kongruu)
   - [Funciones incorporadas](#funciones-incorporadas)
   - [Errores](#errores)
5. [Palabras reservadas](#palabras-reservadas)
6. [Cómo funciona por dentro](#cómo-funciona-por-dentro)
7. [Tests](#tests)
8. [Extensión para VS Code](#extensión-para-vs-code)
9. [Qué falta](#qué-falta)

---

## ¿Por qué esperanto?

El inglés domina la programación, y eso obliga a millones de personas a aprender un idioma ajeno antes de poder escribir código. El esperanto tiene una gramática regular y sin excepciones, un vocabulario que se arma con partes reutilizables, y no pertenece a ningún país.

Esa regularidad se nota en el lenguaje:

| Esperanto | Regla | En gdm |
|---|---|---|
| **-u** (imperativo) | una orden | `presu` (imprimí), `redonu` (devolvé), `haltu` (pará) |
| **mal-** (lo opuesto) | invierte el significado | `vera` → `malvera` (verdadero → falso) |
| **-ilo** (herramienta) | lo que sirve para algo | `konstrui` (construir) → `konstruilo` (constructor) |
| **-o** (sustantivo) | una cosa | `listo`, `klaso`, `funkcio` |
| **-j** (plural) | varios | `ero` (elemento) → `eroj` (elementos) |

---

## Instalación

### Requisitos

- [Rust](https://rustup.rs) (`cargo` y `rustc`).
- En Ubuntu / WSL, además: `sudo apt install build-essential`.

### Instalar el comando `gdm`

Desde la carpeta del proyecto (donde está `Cargo.toml`):

```bash
cargo install --path .
```

Esto compila gdm en modo optimizado y lo instala en `~/.cargo/bin/gdm`. Si la terminal no encuentra el comando, abrí una nueva o corré `source ~/.cargo/env`.

**Después de cambiar el código de gdm**, reinstalá con:

```bash
cargo install --path . --force
```

Para desinstalarlo: `cargo uninstall gdm`.

### Cambiar el nombre del comando

En `Cargo.toml`:

```toml
[[bin]]
name = "otro_nombre"
path = "src/main.rs"
```

---

## Uso

### Ejecutar un archivo

```bash
gdm programo.gdm
```

Durante el desarrollo de gdm, sin instalar: `cargo run -- programo.gdm`.

### Scripts ejecutables (Linux / WSL)

Si la primera línea del archivo es `#!/usr/bin/env gdm`, se puede ejecutar directamente:

```bash
chmod +x programo.gdm
./programo.gdm
```

### Consola interactiva

```bash
gdm
```

```text
gdm 0.1 — por homoj, de homoj. (Ctrl+D por eliri)
> estu a = 20
> a * 2 + 2
42
> "Esperanto"[0..4]
Espe
```

En la consola:
- Las variables, funciones y clases se conservan entre líneas.
- Una expresión sola muestra su valor.
- El `;` final es opcional.
- Si una línea abre un bloque `{` sin cerrarlo, la consola sigue leyendo (con `...`) hasta que se cierre.
- Para salir: **Ctrl+D** (en Windows nativo, Ctrl+Z y Enter).

### Códigos de salida

| Código | Significado |
|---|---|
| 0 | Todo bien |
| 64 | Argumentos mal usados |
| 65 | Error de sintaxis (el programa no llegó a ejecutarse) |
| 66 | No se pudo leer el archivo |
| 70 | Error durante la ejecución |

---

## Manual del lenguaje

### Comentarios y sistema X

```gdm
// Esto es un comentario: llega hasta el final de la línea.
presu "Saluton";  // también puede ir después del código
```

El esperanto usa seis letras con signos: **ĉ ĝ ĥ ĵ ŝ ŭ**. Si tu teclado no las tiene, podés usar el **sistema X**: escribís la letra base seguida de una `x`. gdm las trata como idénticas.

| Con signo | Sistema X |
|---|---|
| ĉ | cx |
| ĝ | gx |
| ĥ | hx |
| ĵ | jx |
| ŝ | sx |
| ŭ | ux |

```gdm
estu cxiuj = 5;
presu ĉiuj;          // 5: es la misma variable
presu vera aux malvera;   // "aux" es la palabra clave "aŭ"
```

---

### Tipos de datos

| Tipo | Significado | Ejemplos |
|---|---|---|
| `entjero` | entero (64 bits) | `42`, `-7` |
| `reelo` | número decimal | `3.14`, `2.0` |
| `teksto` | texto | `"saluton"` |
| `bulea` | booleano | `vera`, `malvera` |
| `nenio` | "nada" (como `null`) | `nenio` |
| `listo` | lista | `[1, 2, 3]` |
| `vortaro` | diccionario | `{"a": 1}` |
| `aro` | conjunto | `aro([1, 2])` |
| `opo` | tupla | `(1, "a")` |
| `stako` | pila | `stako()` |
| `vico` | cola | `vico()` |
| `intervalo` | rango de enteros | `0..10` |

Además, cada **clase**, **interfaz** y **elekto** (enum) que definas es un tipo.

#### Textos y escapes

```gdm
presu "Una línea\nOtra línea";
presu "Ella dijo: \"saluton\"";
```

| Escape | Significado |
|---|---|
| `\n` | salto de línea |
| `\t` | tabulación |
| `\r` | retorno de carro |
| `\"` | comilla |
| `\\` | barra invertida |

#### Enteros y reales

- Entre dos enteros, el resultado es entero: `7 / 2` da `3`.
- Si hay al menos un real, el resultado es real: `7 / 2.0` da `3.5`.
- Los reales siempre se muestran con decimal: `2.0`, no `2`.
- Dividir por cero o pasarse del rango de los enteros es un error, no un resultado raro.

---

### Variables

Se crean con `estu` ("que sea"). El tipo es **opcional**:

```gdm
estu nomo = "Diego";          // sin tipo: acepta cualquier valor
estu aĝo: entjero = 30;       // con tipo: gdm lo controla
aĝo = aĝo + 1;                // asignación (la variable ya existe)
```

Si una variable tiene tipo, cada asignación se controla:

```text
aĝo = "tridek";
[linio 3] Eraro: La variablo 'aĝo' devas esti de tipo entjero, sed ricevis valoron de tipo teksto
```

Un `entjero` se acepta donde se espera un `reelo`: se convierte solo (`5` → `5.0`).

#### Ámbito (scope)

Cada bloque `{ }` tiene sus propias variables. Las que se crean adentro desaparecen al salir, pero las de afuera se pueden modificar desde adentro:

```gdm
estu total = 0;
se vera {
    estu interna = 5;     // solo existe dentro del bloque
    total = interna;      // modifica la variable de afuera
}
presu total;              // 5
```

---

### Operadores

De **menor** a **mayor** precedencia:

| Operadores | Significado |
|---|---|
| `aŭ`, `\|\|` | o lógico |
| `kaj`, `&&` | y lógico |
| `==`, `!=` | igual, distinto |
| `<`, `<=`, `>`, `>=`, `en` | comparación; `en`: "¿está adentro?" |
| `..`, `..=` | rango |
| `+`, `-` | suma, resta, concatenación |
| `*`, `/`, `%` | multiplicación, división, resto |
| `ne`, `!`, `-` | negación lógica, cambio de signo |
| `.`, `[]`, `()` | acceso, índice, llamada |

```gdm
presu 2 + 3 * 4;                  // 14
presu (2 + 3) * 4;                // 20
presu 10 - 3 - 2;                 // 5 (de izquierda a derecha)
presu 3 > 2 kaj ne (1 == 2);      // vera
presu "Aĝo: " + 30;               // "Aĝo: 30": con texto, + concatena
presu 3 en [1, 2, 3];             // vera
```

- `kaj` y `aŭ` son de **cortocircuito**: si con el lado izquierdo ya se sabe el resultado, el derecho no se evalúa.
- `kaj`, `aŭ` y `ne` exigen valores `bulea`: gdm no adivina que `0` o `""` son falsos.
- `==` compara números por valor (`2 == 2.0` es `vera`) y colecciones por contenido (`[1, 2] == [1, 2]` es `vera`). Los objetos de clases solo son iguales si son **el mismo** objeto.

---

### Condicionales

```gdm
estu aĝo = 15;
se aĝo >= 18 {
    presu "plenaĝa";          // adulto
} alie se aĝo > 12 {
    presu "adoleskanto";      // adolescente
} alie {
    presu "infano";           // niño
}
```

La condición tiene que ser `bulea`. Las llaves `{ }` son obligatorias; los paréntesis alrededor de la condición, no.

---

### Ciclos

#### `dum` (mientras)

```gdm
estu i = 1;
dum i <= 3 {
    presu i;
    i = i + 1;
}
```

#### `por` (para cada)

```gdm
por x en [10, 20, 30] {
    presu x;
}

por i, x en ["a", "b", "c"] {     // posición y elemento
    presu i + ": " + x;
}

por i en 0..5 {                   // 0, 1, 2, 3, 4
    presu i;
}

por i en 1..=5 {                  // 1, 2, 3, 4, 5
    presu i;
}
```

`por` recorre listas, textos (letra por letra), rangos, conjuntos, tuplas, pilas, colas y diccionarios (ver [vortaro](#vortaro-diccionario)). La variable del `por` solo existe dentro del ciclo.

#### `haltu` y `daŭrigu`

- `haltu;` sale del ciclo (*break*).
- `daŭrigu;` salta a la próxima vuelta (*continue*).

```gdm
por n en 1..=10 {
    se n % 2 == 1 { daŭrigu; }    // saltea los impares
    se n > 6 { haltu; }           // termina después del 6
    presu n;                      // 2, 4, 6
}
```

Con ciclos anidados, afectan solo al ciclo más cercano. Usarlos fuera de un ciclo es un error que se detecta antes de ejecutar.

---

### Funciones

```gdm
funkcio sumo(a: entjero, b: entjero): entjero {
    redonu a + b;
}

presu sumo(2, 3);    // 5
```

- **Los parámetros llevan tipo siempre.**
- **El tipo de retorno es opcional** (`: entjero` después de los paréntesis). Si se declara, gdm controla que `redonu` devuelva ese tipo y que la función no termine sin `redonu`.
- Sin `redonu`, una función devuelve `nenio`.
- **Se pueden llamar antes de definirlas** en el archivo.
- **Admiten recursión.** Si se pasa de 10.000 llamadas anidadas, gdm corta con un error claro en vez de colgarse.

```gdm
funkcio faktorialo(n: entjero): entjero {
    se n <= 1 { redonu 1; }
    redonu n * faktorialo(n - 1);
}

presu faktorialo(10);    // 3628800
```

Una función ve las **variables globales** y sus **parámetros**, pero no las variables locales de quien la llamó.

---

### Clases y objetos

```gdm
klaso Konto {
    posedanto: teksto;           // campo sin valor inicial: empieza en ""
    saldo: entjero = 0;          // campo con valor inicial

    konstruilo(posedanto: teksto) {
        mem.posedanto = posedanto;
    }

    funkcio deponi(kvanto: entjero) {
        mem.saldo = mem.saldo + kvanto;
    }

    funkcio elpreni(kvanto: entjero): bulea {
        se kvanto > mem.saldo { redonu malvera; }
        mem.saldo = mem.saldo - kvanto;
        redonu vera;
    }
}

estu k = nova Konto("Diego");
k.deponi(100);
presu k.elpreni(30);      // vera
presu k.saldo;            // 70
presu k;                  // Konto { posedanto: "Diego", saldo: 70 }
```

| Concepto | gdm |
|---|---|
| crear un objeto | `nova Klaso(...)` |
| el objeto actual (`this`) | `mem` |
| constructor | `konstruilo(...) { }` |
| método | `funkcio nombre(...) { }` dentro de la clase |
| campo | `nombre: tipo;` o `nombre: tipo = valor;` |

- Los campos sin valor inicial empiezan en `0`, `0.0`, `""`, `malvera`, una colección vacía, o `nenio` si son de una clase.
- No se puede agregar un campo que la clase no declara.
- **Los objetos son referencias**: después de `estu b = a;`, `a` y `b` son el mismo objeto, y modificar uno modifica el otro.

---

### Herencia

```gdm
klaso Besto {
    nomo: teksto;
    konstruilo(nomo: teksto) { mem.nomo = nomo; }
    funkcio paroli(): teksto { redonu "..."; }
    funkcio priskribi(): teksto { redonu mem.nomo + " diras " + mem.paroli(); }
}

klaso Hundo etendas Besto {
    funkcio paroli(): teksto { redonu "Hup!"; }
}

klaso Kato etendas Besto {
    konstruilo(nomo: teksto) {
        patro(nomo);                    // constructor del padre
    }
    funkcio paroli(): teksto {
        redonu "Mjaŭ (kaj ne " + patro.paroli() + ")";   // método del padre
    }
}

presu nova Hundo("Rex").priskribi();    // Rex diras Hup!
presu nova Kato("Mici").priskribi();    // Mici diras Mjaŭ (kaj ne ...)
```

- `etendas` ("extiende"): **herencia simple**, una sola clase padre.
- `patro(...)`: llama al constructor del padre (solo dentro de un `konstruilo`).
- `patro.metodo(...)`: llama a un método del padre.
- Si una clase no tiene constructor, usa el de su padre.
- **Despacho dinámico**: siempre se ejecuta el método de la clase real del objeto, aunque la variable esté declarada con el tipo del padre.
- Las clases se pueden usar antes de definirlas, y el padre puede estar escrito más abajo.

---

### Interfaces

Una interfaz es una lista de métodos que una clase **promete** tener:

```gdm
interfaco Formo {
    funkcio areo(): reelo;
    funkcio nomo(): teksto;
}

klaso Kvadrato realigas Formo {
    flanko: reelo;
    konstruilo(flanko: reelo) { mem.flanko = flanko; }
    funkcio areo(): reelo { redonu mem.flanko * mem.flanko; }
    funkcio nomo(): teksto { redonu "kvadrato"; }
}

funkcio montri(f: Formo) {               // acepta cualquier Formo
    presu f.nomo() + ": " + f.areo();
}

montri(nova Kvadrato(3));                // kvadrato: 9.0
```

- `realigas` ("realiza, implementa"): una clase puede realizar **varias** interfaces: `realigas A, B`.
- Si a la clase le falta un método, o lo tiene con otros parámetros o con otro tipo de retorno, gdm lo informa **antes de ejecutar**.
- No se puede crear un objeto de una interfaz (`nova Formo()` es un error).

---

### Colecciones

Todas las colecciones aceptan un **tipo de elemento opcional** entre `< >`:

```gdm
estu cualquiera = [1, "dos", vera];          // listo: acepta cualquier cosa
estu numeros: listo<entjero> = [1, 2, 3];    // solo enteros
estu edades: vortaro<teksto, entjero> = {};  // claves texto, valores enteros
```

Con tipo, todo lo que se agrega se controla:

```text
numeros.aldoni("kvar");
[linio 2] Eraro: Tiu listo akceptas nur entjero, sed ricevis valoron de tipo teksto
```

Listas, diccionarios, conjuntos, pilas y colas son **referencias** (como los objetos). Las tuplas, los rangos y los textos no se pueden modificar.

#### Índices y cortes

Funcionan con listas, textos y tuplas:

```gdm
estu l = [10, 20, 30, 40, 50];
presu l[0];        // 10
presu l[-1];       // 50 (los negativos cuentan desde el final)
presu l[1..3];     // [20, 30]
presu l[2..];      // [30, 40, 50]
presu l[..2];      // [10, 20]
l[0] = 99;         // modificar (solo listas y diccionarios)
```

#### listo (lista)

```gdm
estu l = [3, 1, 2];
l.aldoni(4);
l.ordigi();
presu l;                 // [1, 2, 3, 4]
presu l.kunigi(", ");    // 1, 2, 3, 4
```

| Método | Qué hace |
|---|---|
| `aldoni(x)` | agrega al final |
| `enmeti(i, x)` | inserta en la posición `i` |
| `forigi(i)` | quita y devuelve el elemento en `i` |
| `forpreni()` | quita y devuelve el último |
| `unua()`, `lasta()` | primero, último |
| `enhavas(x)` | ¿contiene `x`? (igual que `x en l`) |
| `trovi(x)` | posición de `x`, o `-1` |
| `ordigi()` | ordena (solo números o solo textos) |
| `renversi()` | invierte el orden |
| `kunigi(sep)` | une los elementos en un texto |
| `kopio()` | copia independiente |
| `purigi()` | vacía la lista |
| `longo()`, `malplena()` | cantidad, ¿está vacía? |

`[1, 2] + [3]` crea una lista nueva `[1, 2, 3]`.

#### vortaro (diccionario)

```gdm
estu ĉefurboj = {"Argentino": "Bonaero", "Japanio": "Tokio"};
ĉefurboj["Francio"] = "Parizo";
presu ĉefurboj["Japanio"];              // Tokio
presu "Brazilo" en ĉefurboj;            // malvera

por lando, urbo en ĉefurboj {           // clave y valor
    presu lando + " → " + urbo;
}
```

| Método | Qué hace |
|---|---|
| `havas(k)` | ¿existe la clave? (igual que `k en v`) |
| `akiri(k, defecto)` | el valor, o `defecto` si no existe |
| `forigi(k)` | quita y devuelve el valor |
| `ŝlosiloj()` | lista de claves |
| `valoroj()` | lista de valores |
| `eroj()` | lista de tuplas `(clave, valor)` |
| `purigi()` | vacía el diccionario |
| `longo()`, `malplena()` | cantidad, ¿está vacío? |

- Recuerda el **orden** en que se agregaron las claves.
- `por k en v` recorre las claves; `por k, val en v`, claves y valores.
- Leer una clave que no existe es un error; para eso está `akiri`.
- **Claves válidas:** `entjero`, `teksto`, `bulea`, tuplas de esos tipos y variantes de `elekto`. Un `reelo` no puede ser clave, porque `0.1 + 0.2` no es exactamente `0.3`.

#### aro (conjunto)

```gdm
estu a = aro([1, 2, 2, 3]);
presu a;                           // aro{1, 2, 3}
estu b = aro([3, 4]);
presu a.unio(b);                   // aro{1, 2, 3, 4}
presu a.komunaĵo(b);               // aro{3}
presu a.diferenco(b);              // aro{1, 2}
```

| Método | Qué hace |
|---|---|
| `aldoni(x)` | agrega; devuelve `vera` si no estaba |
| `forigi(x)` | quita; devuelve `vera` si estaba |
| `enhavas(x)` | ¿está? (igual que `x en a`) |
| `unio(b)` | unión |
| `komunaĵo(b)` | intersección |
| `diferenco(b)` | los de `a` que no están en `b` |
| `purigi()`, `longo()`, `malplena()` | vaciar, cantidad, ¿vacío? |

#### opo (tupla)

```gdm
funkcio dividi(a: entjero, b: entjero): opo<entjero, entjero> {
    redonu (a / b, a % b);
}

estu r = dividi(17, 5);
presu r;          // (3, 2)
presu r[0];       // 3
presu (1,);       // tupla de un elemento: lleva coma
```

No se puede modificar. Sirve para devolver varios valores o como clave de diccionario.

#### stako (pila)

El último que entra es el primero que sale.

```gdm
estu s: stako<teksto> = stako();
s.puŝi("a");
s.puŝi("b");
presu s.supro();       // b (lo mira sin sacarlo)
presu s.forpreni();    // b
presu s.forpreni();    // a
```

| Método | Qué hace |
|---|---|
| `puŝi(x)` | apila |
| `forpreni()` | desapila y devuelve |
| `supro()` | mira el de arriba |
| `longo()`, `malplena()` | cantidad, ¿vacía? |

#### vico (cola)

El primero que entra es el primero que sale.

```gdm
estu q = vico();
q.envicigi("Ana");
q.envicigi("Bo");
presu q.elvicigi();    // Ana
presu q.unua();        // Bo
```

| Método | Qué hace |
|---|---|
| `envicigi(x)` | encola al final |
| `elvicigi()` | saca y devuelve el primero |
| `unua()` | mira el primero |
| `longo()`, `malplena()` | cantidad, ¿vacía? |

Pilas y colas no tienen índices a propósito: así no se puede sacar un elemento del medio por error.

#### intervalo (rango)

```gdm
presu listo(0..5);      // [0, 1, 2, 3, 4]
presu listo(1..=5);     // [1, 2, 3, 4, 5]
presu 3 en 0..5;        // vera
presu longo(0..5);      // 5
```

#### Crear colecciones desde otras

`listo(x)`, `aro(x)`, `stako(x)` y `vico(x)` aceptan cualquier cosa recorrible; sin argumento, crean la colección vacía:

```gdm
presu listo("abc");          // ["a", "b", "c"]
presu aro("abrakadabra");    // aro{"a", "b", "r", "k", "d"}
presu listo(0..3);           // [0, 1, 2]
```

---

### Textos

Los textos se pueden indexar y recorrer **letra por letra**, también con letras con signos: `"ĉu"[0]` es `"ĉ"` y `longo("ĉu")` es `2`.

```gdm
estu v = "Esperanto";
presu v[0];                         // E
presu v[0..5];                      // Esper
presu v.majuskloj();                // ESPERANTO
presu "a,b,c".dividi(",");          // ["a", "b", "c"]
presu "mondo" en "saluton mondo";   // vera
```

| Método | Qué hace |
|---|---|
| `majuskloj()`, `minuskloj()` | a mayúsculas, a minúsculas |
| `senspacigi()` | quita los espacios de los bordes |
| `enhavas(t)` | ¿contiene `t`? (igual que `t en texto`) |
| `komenciĝas_per(t)`, `finiĝas_per(t)` | ¿empieza con `t`?, ¿termina con `t`? |
| `trovi(t)` | posición de `t`, o `-1` |
| `anstataŭigi(a, b)` | reemplaza `a` por `b` |
| `dividi(sep)` | parte en una lista |
| `longo()`, `malplena()` | cantidad de letras, ¿vacío? |

Los textos no se modifican: `t[0] = "x"` es un error. Para cambiar un texto, se crea uno nuevo con `+` o con cortes.

---

### Enums y kongruu

Un `elekto` ("elección") es un tipo cuyo valor es **una** de varias variantes. Cada variante puede llevar datos:

```gdm
elekto Formo {
    Cirklo(reelo),
    Rektangulo(reelo, reelo),
    Punkto,
}

funkcio areo(f: Formo): reelo {
    kongruu f {
        Formo.Cirklo(r) => { redonu 3.14159 * r * r; }
        Formo.Rektangulo(l, a) => { redonu l * a; }
        Formo.Punkto => { redonu 0.0; }
    }
}

presu areo(Formo.Rektangulo(3, 4));    // 12.0
presu Formo.Cirklo(2);                 // Formo.Cirklo(2.0)
```

`kongruu` ("coincidí") es el *match*: prueba cada caso en orden y ejecuta el primero que encaja.

| Patrón | Encaja con |
|---|---|
| `Formo.Cirklo(r)` | esa variante; `r` recibe el dato |
| `Formo.Punkto` | esa variante, sin datos |
| `Formo.Rektangulo(_, a)` | `_` ignora un dato |
| `42`, `"saluton"`, `vera`, `nenio` | ese valor exacto |
| `alie` | cualquier otra cosa |

```gdm
funkcio nombre(n: entjero): teksto {
    kongruu n {
        1 => { redonu "unu"; }
        2 => { redonu "du"; }
        alie => { redonu "multe"; }
    }
}
```

**Exhaustividad:** si un `kongruu` sobre un `elekto` no cubre todas las variantes y no tiene `alie`, gdm avisa **antes de ejecutar** cuáles faltan:

```text
[linio 8] Eraro: 'kongruu' ne kovras ĉiujn variantojn de 'Formo': mankas Punkto. Aldonu ilin aŭ 'alie'
```

---

### Funciones incorporadas

| Función | Qué hace |
|---|---|
| `presu x;` | imprime (es una instrucción, no lleva paréntesis) |
| `tipo(x)` | el tipo como texto: `"entjero"`, `"listo<teksto>"`, `"Hundo"`... |
| `longo(x)` | cantidad de letras o de elementos |
| `listo(x?)`, `aro(x?)`, `stako(x?)`, `vico(x?)` | crear colecciones |
| `vortaro()` | diccionario vacío (igual que `{}`) |

Si definís una función con el mismo nombre que una incorporada, se usa la tuya.

---

### Errores

gdm informa los errores con su línea, en esperanto:

```text
[linio 12] Eraro: Divido per nulo
```

Hay tres momentos en los que puede aparecer un error:

1. **Al leer el código** (sintaxis): gdm muestra **todos** los errores juntos y no ejecuta nada.
2. **Al cargar el programa**: tipos que no existen, interfaces que una clase no cumple, `kongruu` incompletos, herencia circular. Tampoco se ejecuta nada.
3. **Al ejecutar**: división por cero, índice fuera de rango, tipo equivocado, usar `nenio` como objeto...

Mensajes frecuentes:

| Mensaje | Significado |
|---|---|
| `Mankas ';' ĉe la fino de la ordono` | falta `;` al final de la instrucción |
| `Nedeklarita variablo 'x'` | la variable no existe (¿falta `estu`?) |
| `Divido per nulo` | división por cero |
| `Indekso 5 estas ekster la limoj (longo 3)` | índice fuera de rango |
| `... devas esti de tipo X, sed ricevis valoron de tipo Y` | se esperaba X y llegó Y |
| `Ne eblas atingi 'x' de nenio` | se usó `.x` sobre algo que vale `nenio` |
| `La klaso 'A' ne havas kampon 'x'` | la clase no tiene ese campo |
| `Teksto ne fermita: mankas '"'` | falta la comilla de cierre de un texto |
| `Tro profunda rekursio` | recursión infinita (o demasiado profunda) |

---

## Palabras reservadas

| gdm | Significado | Equivale a |
|---|---|---|
| `estu` | que sea | `let` |
| `funkcio` | función | `function` |
| `redonu` | devolvé | `return` |
| `presu` | imprimí | `print` |
| `se` | si | `if` |
| `alie` | si no, de otro modo | `else` |
| `dum` | mientras | `while` |
| `por` | para | `for` |
| `en` | en | `in` |
| `haltu` | pará | `break` |
| `daŭrigu` | continuá | `continue` |
| `vera` | verdadero | `true` |
| `malvera` | falso | `false` |
| `nenio` | nada | `null` |
| `kaj` | y | `and` |
| `aŭ` | o | `or` |
| `ne` | no | `not` |
| `klaso` | clase | `class` |
| `interfaco` | interfaz | `interface` |
| `etendas` | extiende | `extends` |
| `realigas` | realiza | `implements` |
| `konstruilo` | constructor | `constructor` |
| `nova` | nuevo | `new` |
| `mem` | uno mismo | `this` / `self` |
| `patro` | padre | `super` |
| `elekto` | elección | `enum` |
| `kongruu` | coincidí | `match` |

Nombres de tipos (no son palabras reservadas, pero conviene no usarlos como variables): `entjero`, `reelo`, `teksto`, `bulea`, `listo`, `vortaro`, `aro`, `opo`, `stako`, `vico`, `intervalo`.

---

## Cómo funciona por dentro

gdm es un **intérprete de árbol**: lee el texto, lo convierte en un árbol y lo recorre ejecutándolo.

```text
texto ──► Leksilo ──► tokens ──► Sintaksanalizilo ──► AST ──► Interpretilo ──► resultado
         (lexer)                  (parser)                    (intérprete)
```

| Archivo | Qué hace |
|---|---|
| `src/main.rs` | punto de entrada: archivos, consola, códigos de salida |
| `src/token.rs` | los tipos de token y las palabras clave |
| `src/lexer.rs` | **Leksilo**: texto → tokens (incluye el sistema X y los escapes) |
| `src/ast.rs` | el **árbol de sintaxis**: expresiones, instrucciones, tipos, clases, enums |
| `src/parser.rs` | **Sintaksanalizilo**: tokens → árbol (descenso recursivo, con recuperación de errores) |
| `src/valoro.rs` | los **valores** en ejecución: números, textos, objetos, colecciones |
| `src/interpretilo.rs` | **Interpretilo**: ejecuta el árbol (ámbitos, funciones, clases, tipos, kongruu) |
| `src/kolektoj.rs` | todo lo de colecciones y textos: métodos, índices, `por`, `en` |
| `src/eraro.rs` | el tipo de error compartido por todas las etapas |

Algunas decisiones de diseño:

- **El código está escrito en esperanto, con comentarios en español**: es parte del proyecto en sí y sirve para aprender el idioma leyendo código.
- **El parser no se detiene en el primer error.** Se recupera y sigue, así se ven todos los errores juntos sin errores falsos en cascada.
- **Antes de ejecutar** se registran todas las funciones, clases, interfaces y enums, y se verifican los tipos usados. Por eso se puede usar algo antes de definirlo, y muchos errores aparecen enseguida.
- **Los valores compartidos** (objetos y colecciones) usan `Rc<RefCell<...>>`: varias variables pueden apuntar al mismo valor y modificarlo.
- **`redonu`, `haltu` y `daŭrigu`** viajan por el mismo canal que los errores (`Result`), así atraviesan bloques anidados con el operador `?`.

---

## Tests

```bash
cargo test
```

Hay **131 tests en Rust** que cubren el lexer, el parser y el intérprete, incluidos los mensajes de error.

Además, `test.gdm` es un programa en gdm con **83 pruebas** que se verifican solas:

```bash
gdm test.gdm
```

```text
1. Bazoj
  ✓ aritmetiko kun prioritato
  ✓ krampoj
  ...
Ĉiuj 83 testoj pasis! 🎉
```

En la carpeta `ekzemploj/` hay programas de ejemplo:

| Archivo | Muestra |
|---|---|
| `saluton.gdm` | el primer programa |
| `bazoj.gdm` | variables, tipos, condicionales, ciclos, sistema X |
| `funkcioj.gdm` | funciones y recursión (factorial, Fibonacci) |
| `zumzum.gdm` | FizzBuzz |
| `klasoj.gdm` | clases, herencia, interfaces, referencias |
| `kolektoj.gdm` | todas las colecciones, enums, `kongruu`, `haltu`, `daŭrigu` |
| `eraroj.gdm` | cómo se informan varios errores de sintaxis a la vez |

---

## Extensión para VS Code

La extensión **gdm-lingvo** agrega:

- **Colores** para palabras clave, tipos, clases, enums, textos, números y comentarios.
- **Edición:** Ctrl+/ comenta líneas; se cierran solos `{`, `(` y `"`; indentación automática.
- **Snippets:** escribí la palabra y apretá Tab.

| Snippet | Genera |
|---|---|
| `estu`, `estut` | variable, variable con tipo |
| `se`, `sealie` | condicional |
| `dum`, `por`, `pori` | ciclos |
| `funkcio` | función |
| `klaso`, `etendas`, `interfaco`, `nova` | clases |
| `elekto`, `kongruu` | enum y match |
| `listo`, `vortaro` | colecciones con tipo |

Para instalarla: en VS Code, panel de extensiones → `...` → **Install from VSIX...** → elegí `gdm-lingvo-X.Y.Z.vsix`. Desde la terminal: `code --install-extension gdm-lingvo-X.Y.Z.vsix`.

---

## Qué falta

Ideas para las próximas versiones:

- [ ] Leer lo que escribe el usuario (`legu()`).
- [ ] Definir cómo se imprime un objeto (un método `al_teksto()`).
- [ ] Interfaces que hereden de otras interfaces.
- [ ] Clases abstractas y métodos estáticos.
- [ ] Funciones como valores (pasar una función a otra, lambdas).
- [ ] Métodos en los `elekto`.
- [ ] Importar otros archivos `.gdm`.
- [ ] Manejo de errores dentro del lenguaje (`provu` / `kaptu`, como `try` / `catch`).
- [ ] Liberar la memoria de objetos que se apuntan entre sí (hoy se liberan al terminar el programa).
