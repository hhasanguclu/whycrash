<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### Warum ist mein PC abgestürzt?

WhyCrash liest Ihre Windows-Ereignisprotokolle und Absturzabbilder und erklärt Bluescreens, plötzliches Ausschalten, Einfrieren und App-Abstürze in klarer Sprache, mit konkreten Schritten zur Lösung.

[English](../README.md) · [Türkçe](README.tr.md) · **Deutsch** · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [简体中文](README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[Für Windows herunterladen](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Website](https://hhasanguclu.github.io/whycrash/?lang=de)

<img src="../assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## Was es findet

- **Bluescreens entschlüsselt.** Jeder Stoppcode (etwa VIDEO_TDR_FAILURE oder IRQL_NOT_LESS_OR_EQUAL) wird in einfachen Worten erklärt, mit wahrscheinlicher Ursache und Lösung.
- **Plötzliches Ausschalten und Einfrieren.** Unterscheidet einen Stromausfall von einem eingefrorenen PC, der per Netzschalter ausgeschaltet wurde, und nennt die üblichen Verdächtigen.
- **Grafiktreiber-Probleme.** Fasst Grafiktreiber-Resets, Grafik-Bluescreens und Spielabstürze zu einem Befund zusammen und nennt den Hersteller: NVIDIA, AMD oder Intel.
- **Wiederkehrende App-Abstürze.** Gruppiert Abstürze nach Programm und fehlerhaftem Modul und erkennt, wenn viele Programme an derselben Stelle scheitern, ein Zeichen für ein systemweites Problem.
- **Frühe Hardware-Warnungen.** Zeigt korrigierte Hardwarefehler (WHEA) und Datenträgerfehler, bevor daraus Abstürze oder Datenverlust werden.
- **Ein Bericht zum Teilen.** Speichern oder kopieren Sie einen sauberen Textbericht für Freunde, ein Forum oder eine Werkstatt. Für Skripte gibt es JSON.

## So funktioniert's

1. **Herunterladen und starten.** Laden Sie whycrash.exe herunter und doppelklicken Sie darauf, oder starten Sie es im Windows Terminal. Keine Installation.
2. **Liest nur, ändert nie.** WhyCrash liest die System- und Anwendungsprotokolle sowie die Köpfe von Absturzabbildern. Es ändert nichts und sendet nichts.
3. **Befunde lesen.** Die ernstesten Muster stehen oben. Öffnen Sie einen Befund für Ursache und nummerierte Lösungsschritte.

## Download

Die neueste whycrash.exe für 64-Bit-Windows 10 oder 11. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Alle Versionen](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen warnt eventuell vor einem neuen, unsignierten Programm. Klicken Sie auf "Weitere Informationen" und dann auf "Trotzdem ausführen". Der Quellcode ist öffentlich, und jede Version wird von GitHub Actions gebaut.

## Verwendung

```bat
whycrash                          :: interaktive Ansicht öffnen
whycrash --demo                   :: mit Beispieldaten ausprobieren
whycrash report --days 90 --lang tr  :: Bericht der letzten 90 Tage auf Türkisch ausgeben
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON für Skripte, reines ASCII für alte Konsolen
```

## Tasten

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | In einer Liste bewegen |
| <kbd>Enter</kbd> | Details öffnen |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Ansicht wechseln |
| <kbd>P</kbd> | Zeitraum: 7, 30, 90, 365 Tage |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Ereignisse filtern |
| <kbd>/</kbd> | Suchen |
| <kbd>E</kbd> · <kbd>C</kbd> | Bericht speichern oder kopieren |
| <kbd>L</kbd> | Sprache |
| <kbd>?</kbd> · <kbd>Q</kbd> | Hilfe · Beenden |

## Bildschirmfotos

<table><tr><td><img src="../assets/en-events.svg" alt="Ereignisse"></td><td><img src="../assets/en-detail.svg" alt="Details"></td></tr></table>

## Was es liest

- **Systemprotokoll:** Bluescreens (Kernel-Power 41, BugCheck 1001), plötzliches Ausschalten, Grafiktreiber-Resets (4101), Hardwarefehler (WHEA-Logger), Datenträger- und Dateisystemfehler.
- **Anwendungsprotokoll:** Programmabstürze (1000), .NET-Abstürze (1026) und hängende Programme (1002).
- **Absturzabbilder:** nur der Kopf der Dateien in `C:\Windows\Minidump` (Stoppcode und Parameter). Dafür sind Administratorrechte nötig; alles andere funktioniert ohne.

## Datenschutz

WhyCrash arbeitet komplett offline. Es verbindet sich nie mit dem Internet, ändert nichts am System und sammelt keine Daten. Ein Bericht wird nur gespeichert, wenn Sie E drücken.

## Fragen

<details><summary><b>Ist es sicher?</b></summary>

Ja. WhyCrash liest nur Protokolle. Es installiert keine Treiber, ändert keine Einstellungen, putzt keine Registry und verbindet sich nicht mit dem Internet.

</details>

<details><summary><b>Brauche ich Administratorrechte?</b></summary>

Nein. Ohne sie liest WhyCrash trotzdem die Ereignisprotokolle. Mit ihnen kann es zusätzlich Absturzabbilder lesen.

</details>

<details><summary><b>Repariert es meinen PC?</b></summary>

Es sagt Ihnen Schritt für Schritt, was schiefging und was zu tun ist. Jede Änderung bleibt in Ihrer Hand.

</details>

<details><summary><b>Welche Sprachen gibt es?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский und 简体中文. WhyCrash folgt Ihrer Windows-Sprache; mit L wechseln Sie.

</details>

<details><summary><b>Das Fenster sieht kaputt aus. Was tun?</b></summary>

Nutzen Sie Windows Terminal für das beste Ergebnis. Bei alten Konsolen oder Schriften starten Sie mit --ascii.

</details>

## Aus dem Quellcode bauen

Sie brauchen [Rust](https://rustup.rs) 1.88 oder neuer.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Tests und Demo laufen auf jedem System; echte Protokolle gibt es nur unter Windows. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Beim Übersetzen helfen

Alle Texte liegen in einer Datei pro Sprache in [`locales/`](../locales). Kopieren Sie `en.toml`, übersetzen Sie die Werte, tragen Sie die Sprache in `LANGS` in `src/i18n.rs` ein und führen Sie `cargo test` aus: Die Tests prüfen, dass jeder Schlüssel und Platzhalter vorhanden ist.

## Lizenz

MIT. Siehe [LICENSE](../LICENSE).

<sub>WhyCrash ist ein unabhängiges Projekt und steht in keiner Verbindung zu Microsoft.</sub>
