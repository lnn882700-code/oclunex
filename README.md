# Oclunex 0.5.0

Biblioteca local de Rust para preparar resúmenes con campos limitados. Edición 2024, licencia GPL-3.0-only. Versión modular reconstruida con el código disponible de la conversación. No se ha publicado en crates.io.

## Elegir qué se compila

En el Cargo.toml del consumidor usa una sola declaración. Ajusta la ruta a la carpeta que contiene Cargo.toml.

~~~toml
[dependencies]
oclunex = { path = "../oclunex", default-features = false, features = ["security"] }
~~~

| Perfil | Funciones | Dependencias externas |
|---|---|---|
| Sin opciones y sin predeterminadas | Núcleo, políticas, metadatos, diagnósticos básicos, transporte y salida de texto o JSON | Ninguna |
| security | Núcleo, revisión de indicios, escape de terminal, Private | Ninguna |
| git | Núcleo y resumen numstat | Ninguna |
| json | Núcleo, entrada JSON, Cargo y serialización Serde | Serde y serde_json con sus dependencias |
| developer | git y json | Las de json |
| cli | Añade el ejecutable con las órdenes habilitadas | Las de las opciones elegidas |
| full | security, developer y cli | Las de json |
| Predeterminado | security, git y cli | Ninguna |

El núcleo siempre permanece activo. Las opciones de Cargo son aditivas. Si otra dependencia activa más funciones para el mismo paquete pueden combinarse. Comprueba el árbol final con `cargo tree -e features`. La separación organiza la compilación, no aísla procesos ni concede permisos.

## Para ciberseguridad

~~~rust
use oclunex::security::{Private, screening, terminal};
let etiqueta = Private::new("dato de ejemplo");
assert_eq!(etiqueta.to_string(), "[REDACTED]");
assert!(screening::inspect("12:30 pwd=ejemplo").unwrap().credential);
assert_eq!(terminal::field("a\rb"), "a\\rb");
~~~

Private enmascara Display y Debug. No borra la memoria. terminal escapa controles y conserva el texto visible. review busca indicios y puede equivocarse. Nunca publiques un registro original por haber obtenido un resultado negativo.

## Para desarrollo

Cambia la lista de funciones a `["developer"]`.

~~~rust
use oclunex::{Report, developer::structured};
let cambios = Report::git(b"1\t2\tprivado.txt\0").unwrap();
assert!(!cambios.to_string().contains("privado"));
let build = structured::cargo(br#"{"reason":"build-finished","success":true}"#).unwrap();
assert!(build.to_string().contains("success: true"));
~~~

Los lectores git_reader y cargo_reader aceptan BufRead. Comprueba también el estado del productor. Git puede aceptar un flujo cortado entre registros. El límite es 16 MiB para Git y Cargo, 1 MiB por evento de Cargo y 64 KiB para review, diagnostic y remote en consola. Limita la espera de productores externos. El máximo de entrada no garantiza un máximo de memoria.

## Para usar la consola

Desde la carpeta oclunex ejecuta cualquiera de estas órdenes.

~~~sh
cargo run --locked --no-default-features --features security,cli -- --help
cargo run --locked --no-default-features --features developer,cli -- --help
cargo run --locked --features full -- --json metadata Cargo.toml
cargo run --locked --features full -- --json --support metadata Cargo.toml
~~~

El modo mínimo evita rutas y nombres. El modo de soporte puede incluir línea, permisos y rango de tamaño. Los recuentos y protocolos pueden revelar información indirecta. Comparte únicamente la salida revisada de un resumen correcto. Los nombres pueden permanecer en el historial o argumentos del sistema.

## Verificar

En un entorno de confianza con Python 3, Git, Rust 1.90, rustfmt y Clippy ejecuta `sh scripts/verify.sh`. Cargo puede descargar paquetes al preparar JSON. Para compilar solo las funciones predeterminadas con rustc sin Cargo usa `sh scripts/offline.sh`. Ejecuta scripts/share-git.sh mediante Bash desde un repositorio de confianza tras esa compilación.

El código está en src/core, src/security, src/developer y src/cli. Las rutas cortas oclunex::screening, oclunex::terminal, oclunex::Private y oclunex::structured se reexportan cuando se activa su función. El ejecutable está ahora en src/cli/main.rs.
