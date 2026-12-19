<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### ¿Por qué se colgó mi PC?

WhyCrash lee los registros de eventos y los volcados de Windows, y explica con palabras sencillas las pantallas azules, los apagados repentinos, los congelamientos y los cierres de programas, con pasos claros para solucionarlos.

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · **Español** · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [简体中文](README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[Descargar para Windows](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Sitio web](https://hhasanguclu.github.io/whycrash/?lang=es)

<img src="../assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## Qué encuentra

- **Pantallas azules descifradas.** Cada código de detención (como VIDEO_TDR_FAILURE o IRQL_NOT_LESS_OR_EQUAL) se explica con palabras sencillas, con la causa probable y qué hacer.
- **Apagados repentinos y congelamientos.** Distingue un corte de luz de un PC congelado que se apagó con el botón, y señala a los sospechosos habituales.
- **Problemas del controlador gráfico.** Une reinicios del controlador gráfico, pantallas azules gráficas y cierres de juegos en un solo hallazgo, y nombra al fabricante: NVIDIA, AMD o Intel.
- **Cierres de apps que se repiten.** Agrupa los fallos por programa y por módulo, y detecta cuando muchos programas fallan en el mismo sitio, señal de un problema general.
- **Avisos tempranos de hardware.** Muestra errores de hardware corregidos (WHEA) y errores de disco antes de que se conviertan en fallos o pérdida de archivos.
- **Un informe para compartir.** Guarda o copia un informe de texto limpio para enviarlo a un amigo, un foro o un servicio técnico. Hay salida JSON para scripts.

## Cómo funciona

1. **Descarga y ejecuta.** Descarga whycrash.exe y haz doble clic, o ejecútalo desde Windows Terminal. No hay que instalar nada.
2. **Lee, nunca cambia.** WhyCrash lee los registros Sistema y Aplicación y las cabeceras de los volcados. No cambia nada y no envía nada.
3. **Lee los hallazgos.** Los patrones más graves aparecen primero. Abre uno para ver qué pasó, la causa probable y los pasos numerados para solucionarlo.

## Descargar

Descarga el último whycrash.exe para Windows 10 u 11 de 64 bits. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Todas las versiones](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen puede advertir de un programa nuevo sin firmar. Haz clic en "Más información" y luego en "Ejecutar de todas formas". El código es público y cada versión la compila GitHub Actions.

## Uso

```bat
whycrash                          :: abrir la vista interactiva
whycrash --demo                   :: probarlo con datos de ejemplo
whycrash report --days 90 --lang tr  :: imprimir un informe de los últimos 90 días, en turco
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON para scripts, ASCII puro para consolas antiguas
```

## Teclas

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | Moverse en una lista |
| <kbd>Enter</kbd> | Abrir detalles |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Cambiar de pantalla |
| <kbd>P</kbd> | Periodo: 7, 30, 90, 365 días |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Filtrar eventos |
| <kbd>/</kbd> | Buscar |
| <kbd>E</kbd> · <kbd>C</kbd> | Guardar o copiar el informe |
| <kbd>L</kbd> | Idioma |
| <kbd>?</kbd> · <kbd>Q</kbd> | Ayuda · Salir |

## Capturas

<table><tr><td><img src="../assets/en-events.svg" alt="Eventos"></td><td><img src="../assets/en-detail.svg" alt="Detalles"></td></tr></table>

## Qué lee

- **Registro del sistema:** pantallas azules (Kernel-Power 41, BugCheck 1001), apagados repentinos, reinicios del controlador gráfico (4101), errores de hardware (WHEA-Logger), errores de disco y del sistema de archivos.
- **Registro de aplicaciones:** cierres de programas (1000), fallos de .NET (1026) y programas que no responden (1002).
- **Volcados de memoria:** solo la cabecera de los archivos de `C:\Windows\Minidump` (código de detención y parámetros). Leerlos requiere permisos de administrador; todo lo demás funciona sin ellos.

## Privacidad

WhyCrash funciona totalmente sin conexión. Nunca se conecta a internet, nunca cambia tu sistema y nunca recopila datos. Solo guarda un informe cuando pulsas E.

## Preguntas

<details><summary><b>¿Es seguro ejecutarlo?</b></summary>

Sí. WhyCrash solo lee registros. No instala controladores, no cambia ajustes, no limpia el registro y no se conecta a internet.

</details>

<details><summary><b>¿Necesito permisos de administrador?</b></summary>

No. Sin ellos WhyCrash lee igualmente los registros de eventos. Con ellos también puede leer los volcados para más detalle.

</details>

<details><summary><b>¿Arreglará mi PC?</b></summary>

Te dice qué salió mal y qué hacer, paso a paso. Tú decides cada cambio.

</details>

<details><summary><b>¿Qué idiomas admite?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский y 简体中文. WhyCrash usa el idioma de tu Windows; pulsa L para cambiarlo.

</details>

<details><summary><b>La ventana se ve rota. ¿Qué hago?</b></summary>

Usa Windows Terminal para el mejor resultado. En consolas o fuentes antiguas, inícialo con --ascii.

</details>

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) 1.88 o posterior.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Las pruebas y la demo funcionan en cualquier sistema; leer registros reales requiere Windows. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Ayuda a traducir

Todos los textos están en un archivo por idioma en [`locales/`](../locales). Copia `en.toml`, traduce los valores, añade el idioma a `LANGS` en `src/i18n.rs` y ejecuta `cargo test`: las pruebas comprueban que estén todas las claves y marcadores.

## Licencia

MIT. Consulta [LICENSE](../LICENSE).

<sub>WhyCrash es un proyecto independiente y no está afiliado a Microsoft.</sub>
