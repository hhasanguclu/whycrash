// Builds README.md and i18n/README.<lang>.md from the website texts plus a few
// README-only strings. Run: node tools/readme.js  (from the repository root)
const fs = require("fs");
const path = require("path");
const root = path.join(__dirname, "..");
const window = {};
new Function("window", fs.readFileSync(path.join(root, "site/i18n.js"), "utf8"))(window);
const SITE = window.WHYCRASH_I18N;
const REPO = process.env.WHYCRASH_REPO || "hhasanguclu/whycrash";
const PAGES = `https://${REPO.split("/")[0].toLowerCase()}.github.io/${REPO.split("/")[1]}/`;

const R = {
  en: { quit: "Quit", website: "Website", shots: "Screenshots", reads: "What it reads", privacy: "Privacy",
    reads_list: ["**System log:** blue screens (Kernel-Power 41, BugCheck 1001), sudden shutdowns, display driver resets (4101), hardware errors (WHEA-Logger), disk and file system errors.", "**Application log:** program crashes (1000), .NET crashes (1026) and frozen programs (1002).", "**Crash dumps:** only the header of files in `C:\\Windows\\Minidump` (stop code and parameters). Reading them needs administrator rights; everything else works without."],
    privacy_d: "WhyCrash works fully offline. It never connects to the internet, never changes your system and never collects data. A report is only saved when you press E.",
    build: "Build from source", build_d: "You need [Rust](https://rustup.rs) 1.88 or newer.",
    tests_d: "Tests and the demo run on any system; reading real logs needs Windows.",
    translate: "Help translate", translate_d: "All texts live in one file per language in [`locales/`](../locales). Copy `en.toml`, translate the values, add the language to `LANGS` in `src/i18n.rs` and run `cargo test`: the tests check that every key and placeholder is there.",
    license: "License", license_d: "MIT. See [LICENSE](../LICENSE).", disclaimer: "WhyCrash is an independent project and is not affiliated with Microsoft." },
  tr: { quit: "Çıkış", website: "Web sitesi", shots: "Ekran görüntüleri", reads: "Neleri okur", privacy: "Gizlilik",
    reads_list: ["**Sistem günlüğü:** mavi ekranlar (Kernel-Power 41, BugCheck 1001), ani kapanmalar, ekran sürücüsü sıfırlamaları (4101), donanım hataları (WHEA-Logger), disk ve dosya sistemi hataları.", "**Uygulama günlüğü:** program çökmeleri (1000), .NET çökmeleri (1026) ve donan programlar (1002).", "**Çökme dökümleri:** `C:\\Windows\\Minidump` içindeki dosyaların yalnızca başlığı (durdurma kodu ve parametreler). Bunları okumak için yönetici izni gerekir; geri kalan her şey izinsiz çalışır."],
    privacy_d: "WhyCrash tamamen çevrimdışı çalışır. İnternete asla bağlanmaz, sisteminizi değiştirmez ve veri toplamaz. Rapor yalnızca E tuşuna bastığınızda kaydedilir.",
    build: "Kaynaktan derleme", build_d: "[Rust](https://rustup.rs) 1.88 veya daha yenisi gerekir.",
    tests_d: "Testler ve demo her sistemde çalışır; gerçek günlükleri okumak için Windows gerekir.",
    translate: "Çeviriye yardım edin", translate_d: "Tüm metinler [`locales/`](../locales) klasöründe, her dil için tek bir dosyada durur. `en.toml` dosyasını kopyalayın, değerleri çevirin, dili `src/i18n.rs` içindeki `LANGS` listesine ekleyin ve `cargo test` çalıştırın: testler her anahtarın ve yer tutucunun eksiksiz olduğunu denetler.",
    license: "Lisans", license_d: "MIT. Bkz. [LICENSE](../LICENSE).", disclaimer: "WhyCrash bağımsız bir projedir ve Microsoft ile bağlantılı değildir." },
  de: { quit: "Beenden", website: "Website", shots: "Bildschirmfotos", reads: "Was es liest", privacy: "Datenschutz",
    reads_list: ["**Systemprotokoll:** Bluescreens (Kernel-Power 41, BugCheck 1001), plötzliches Ausschalten, Grafiktreiber-Resets (4101), Hardwarefehler (WHEA-Logger), Datenträger- und Dateisystemfehler.", "**Anwendungsprotokoll:** Programmabstürze (1000), .NET-Abstürze (1026) und hängende Programme (1002).", "**Absturzabbilder:** nur der Kopf der Dateien in `C:\\Windows\\Minidump` (Stoppcode und Parameter). Dafür sind Administratorrechte nötig; alles andere funktioniert ohne."],
    privacy_d: "WhyCrash arbeitet komplett offline. Es verbindet sich nie mit dem Internet, ändert nichts am System und sammelt keine Daten. Ein Bericht wird nur gespeichert, wenn Sie E drücken.",
    build: "Aus dem Quellcode bauen", build_d: "Sie brauchen [Rust](https://rustup.rs) 1.88 oder neuer.",
    tests_d: "Tests und Demo laufen auf jedem System; echte Protokolle gibt es nur unter Windows.",
    translate: "Beim Übersetzen helfen", translate_d: "Alle Texte liegen in einer Datei pro Sprache in [`locales/`](../locales). Kopieren Sie `en.toml`, übersetzen Sie die Werte, tragen Sie die Sprache in `LANGS` in `src/i18n.rs` ein und führen Sie `cargo test` aus: Die Tests prüfen, dass jeder Schlüssel und Platzhalter vorhanden ist.",
    license: "Lizenz", license_d: "MIT. Siehe [LICENSE](../LICENSE).", disclaimer: "WhyCrash ist ein unabhängiges Projekt und steht in keiner Verbindung zu Microsoft." },
  es: { quit: "Salir", website: "Sitio web", shots: "Capturas", reads: "Qué lee", privacy: "Privacidad",
    reads_list: ["**Registro del sistema:** pantallas azules (Kernel-Power 41, BugCheck 1001), apagados repentinos, reinicios del controlador gráfico (4101), errores de hardware (WHEA-Logger), errores de disco y del sistema de archivos.", "**Registro de aplicaciones:** cierres de programas (1000), fallos de .NET (1026) y programas que no responden (1002).", "**Volcados de memoria:** solo la cabecera de los archivos de `C:\\Windows\\Minidump` (código de detención y parámetros). Leerlos requiere permisos de administrador; todo lo demás funciona sin ellos."],
    privacy_d: "WhyCrash funciona totalmente sin conexión. Nunca se conecta a internet, nunca cambia tu sistema y nunca recopila datos. Solo guarda un informe cuando pulsas E.",
    build: "Compilar desde el código", build_d: "Necesitas [Rust](https://rustup.rs) 1.88 o posterior.",
    tests_d: "Las pruebas y la demo funcionan en cualquier sistema; leer registros reales requiere Windows.",
    translate: "Ayuda a traducir", translate_d: "Todos los textos están en un archivo por idioma en [`locales/`](../locales). Copia `en.toml`, traduce los valores, añade el idioma a `LANGS` en `src/i18n.rs` y ejecuta `cargo test`: las pruebas comprueban que estén todas las claves y marcadores.",
    license: "Licencia", license_d: "MIT. Consulta [LICENSE](../LICENSE).", disclaimer: "WhyCrash es un proyecto independiente y no está afiliado a Microsoft." },
  fr: { quit: "Quitter", website: "Site web", shots: "Captures d'écran", reads: "Ce qu'il lit", privacy: "Confidentialité",
    reads_list: ["**Journal Système :** écrans bleus (Kernel-Power 41, BugCheck 1001), arrêts brutaux, réinitialisations du pilote graphique (4101), erreurs matérielles (WHEA-Logger), erreurs de disque et de système de fichiers.", "**Journal Application :** plantages de programmes (1000), plantages .NET (1026) et programmes qui ne répondent plus (1002).", "**Fichiers de vidage :** uniquement l'en-tête des fichiers de `C:\\Windows\\Minidump` (code d'arrêt et paramètres). Il faut des droits d'administrateur pour les lire ; tout le reste fonctionne sans."],
    privacy_d: "WhyCrash fonctionne entièrement hors ligne. Il ne se connecte jamais à internet, ne modifie jamais votre système et ne collecte aucune donnée. Un rapport n'est enregistré que si vous appuyez sur E.",
    build: "Compiler depuis les sources", build_d: "Il faut [Rust](https://rustup.rs) 1.88 ou plus récent.",
    tests_d: "Les tests et la démo tournent sur tout système ; lire de vrais journaux nécessite Windows.",
    translate: "Aider à traduire", translate_d: "Tous les textes sont dans un fichier par langue dans [`locales/`](../locales). Copiez `en.toml`, traduisez les valeurs, ajoutez la langue à `LANGS` dans `src/i18n.rs` et lancez `cargo test` : les tests vérifient que chaque clé et chaque variable sont présentes.",
    license: "Licence", license_d: "MIT. Voir [LICENSE](../LICENSE).", disclaimer: "WhyCrash est un projet indépendant, sans lien avec Microsoft." },
  pt: { quit: "Sair", website: "Site", shots: "Capturas de tela", reads: "O que ele lê", privacy: "Privacidade",
    reads_list: ["**Log do sistema:** telas azuis (Kernel-Power 41, BugCheck 1001), desligamentos repentinos, reinícios do driver de vídeo (4101), erros de hardware (WHEA-Logger), erros de disco e do sistema de arquivos.", "**Log de aplicativos:** falhas de programas (1000), falhas do .NET (1026) e programas travados (1002).", "**Despejos de falha:** só o cabeçalho dos arquivos em `C:\\Windows\\Minidump` (código de parada e parâmetros). Ler esses arquivos exige permissão de administrador; todo o resto funciona sem ela."],
    privacy_d: "O WhyCrash funciona totalmente offline. Ele nunca se conecta à internet, nunca altera o sistema e nunca coleta dados. Um relatório só é salvo quando você pressiona E.",
    build: "Compilar a partir do código", build_d: "Você precisa do [Rust](https://rustup.rs) 1.88 ou mais recente.",
    tests_d: "Os testes e a demonstração rodam em qualquer sistema; ler logs reais exige Windows.",
    translate: "Ajude a traduzir", translate_d: "Todos os textos ficam em um arquivo por idioma em [`locales/`](../locales). Copie `en.toml`, traduza os valores, adicione o idioma em `LANGS` no `src/i18n.rs` e rode `cargo test`: os testes conferem se todas as chaves e marcadores estão presentes.",
    license: "Licença", license_d: "MIT. Veja [LICENSE](../LICENSE).", disclaimer: "O WhyCrash é um projeto independente e não tem relação com a Microsoft." },
  ru: { quit: "Выход", website: "Сайт", shots: "Скриншоты", reads: "Что он читает", privacy: "Конфиденциальность",
    reads_list: ["**Журнал «Система»:** синие экраны (Kernel-Power 41, BugCheck 1001), внезапные отключения, сбросы видеодрайвера (4101), аппаратные ошибки (WHEA-Logger), ошибки диска и файловой системы.", "**Журнал «Приложение»:** сбои программ (1000), сбои .NET (1026) и зависшие программы (1002).", "**Дампы памяти:** только заголовок файлов в `C:\\Windows\\Minidump` (код остановки и параметры). Для этого нужны права администратора; всё остальное работает без них."],
    privacy_d: "WhyCrash работает полностью офлайн. Он никогда не подключается к интернету, ничего не меняет в системе и не собирает данные. Отчёт сохраняется только по нажатию E.",
    build: "Сборка из исходников", build_d: "Нужен [Rust](https://rustup.rs) 1.88 или новее.",
    tests_d: "Тесты и демо работают на любой системе; для чтения настоящих журналов нужна Windows.",
    translate: "Помогите с переводом", translate_d: "Все тексты лежат в отдельном файле для каждого языка в [`locales/`](../locales). Скопируйте `en.toml`, переведите значения, добавьте язык в `LANGS` в `src/i18n.rs` и запустите `cargo test`: тесты проверят, что все ключи и подстановки на месте.",
    license: "Лицензия", license_d: "MIT. См. [LICENSE](../LICENSE).", disclaimer: "WhyCrash — независимый проект, не связанный с Microsoft." },
  zh: { quit: "退出", website: "网站", shots: "截图", reads: "读取哪些内容", privacy: "隐私",
    reads_list: ["**系统日志：**蓝屏（Kernel-Power 41、BugCheck 1001）、意外关机、显卡驱动重置（4101）、硬件错误（WHEA-Logger）、磁盘和文件系统错误。", "**应用程序日志：**程序崩溃（1000）、.NET 崩溃（1026）和无响应的程序（1002）。", "**崩溃转储：**只读取 `C:\\Windows\\Minidump` 中文件的文件头（停止代码和参数）。读取它们需要管理员权限；其他功能无需管理员权限。"],
    privacy_d: "WhyCrash 完全离线运行。它从不联网、从不修改系统，也从不收集数据。只有按下 E 时才会保存报告。",
    build: "从源代码构建", build_d: "需要 [Rust](https://rustup.rs) 1.88 或更新版本。",
    tests_d: "测试和演示可在任何系统上运行；读取真实日志需要 Windows。",
    translate: "帮助翻译", translate_d: "所有文本都按语言保存在 [`locales/`](../locales) 中，每种语言一个文件。复制 `en.toml`，翻译其中的值，把语言加入 `src/i18n.rs` 的 `LANGS`，然后运行 `cargo test`：测试会检查每个键和占位符是否齐全。",
    license: "许可证", license_d: "MIT。见 [LICENSE](../LICENSE)。", disclaimer: "WhyCrash 是独立项目，与 Microsoft 无关。" },
};

const LOGO = fs.readFileSync(path.join(root, "site/index.html"), "utf8")
  .match(/<pre class="logo"[^>]*>\n([\s\S]*?)<\/pre>/)[1]
  .replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&");

function readme(lang) {
  const s = SITE[lang], r = R[lang], top = lang === "en";
  const up = top ? "" : "../";
  const fix = (t) => (top ? t.replace(/\]\(\.\.\//g, "](") : t);
  const shot = (name) => `${up}assets/${lang === "tr" ? "tr" : "en"}-${name}.svg`;
  const langs = Object.keys(SITE).map((c) => {
    const href = c === "en" ? `${up}README.md` : top ? `i18n/README.${c}.md` : `README.${c}.md`;
    return c === lang ? `**${SITE[c]._name}**` : `[${SITE[c]._name}](${href})`;
  }).join(" · ");
  const gh = `https://github.com/${REPO}`;
  const exe = `${gh}/releases/latest/download/whycrash.exe`;
  const L = [];
  L.push(`<div align="center">`, "", "```", LOGO, "```", "", `### ${s.tagline}`, "", s.lead, "", langs, "",
    `[![CI](${gh}/actions/workflows/ci.yml/badge.svg)](${gh}/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/${REPO})](${gh}/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](${up}LICENSE)`,
    "", `**[${s.download_btn}](${exe})** · [${r.website}](${PAGES}?lang=${lang})`, "",
    `<img src="${shot("overview")}" alt="WhyCrash" width="900">`, "", `</div>`, "");
  L.push(`## ${s.features_title}`, "");
  for (let i = 1; i <= 6; i++) L.push(`- **${s[`f${i}_t`]}.** ${s[`f${i}_d`]}`);
  L.push("", `## ${s.how_title}`, "");
  for (let i = 1; i <= 3; i++) L.push(`${i}. **${s[`s${i}_t`]}.** ${s[`s${i}_d`]}`);
  L.push("", `## ${s.download_title}`, "", `${s.download_d} **[whycrash.exe](${exe})** · [${s.all_releases}](${gh}/releases)`, "", `> ${s.smartscreen}`, "");
  L.push(`## ${s.usage_title}`, "", "```bat",
    `whycrash                          :: ${s.u1}`,
    `whycrash --demo                   :: ${s.u2}`,
    `whycrash report --days 90 --lang tr  :: ${s.u3}`,
    `whycrash report --json --out r.json`,
    `whycrash --ascii --no-color       :: ${s.u4}`, "```", "");
  L.push(`## ${s.keys_title}`, "", `| | |`, `|---|---|`,
    `| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | ${s.k_move} |`,
    `| <kbd>Enter</kbd> | ${s.k_enter} |`,
    `| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | ${s.k_tab} |`,
    `| <kbd>P</kbd> | ${s.k_period} |`,
    `| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | ${s.k_filter} |`,
    `| <kbd>/</kbd> | ${s.k_search} |`,
    `| <kbd>E</kbd> · <kbd>C</kbd> | ${s.k_export} |`,
    `| <kbd>L</kbd> | ${s.k_lang} |`,
    `| <kbd>?</kbd> · <kbd>Q</kbd> | ${s.tab_help} · ${r.quit} |`, "");
  L.push(`## ${r.shots}`, "", `<table><tr><td><img src="${shot("events")}" alt="${s.tab_events}"></td><td><img src="${shot("detail")}" alt="${s.tab_detail}"></td></tr></table>`, "");
  L.push(`## ${r.reads}`, "", ...r.reads_list.map((x) => `- ${x}`), "", `## ${r.privacy}`, "", r.privacy_d, "");
  L.push(`## ${s.faq_title}`, "");
  for (let i = 1; i <= 5; i++) L.push(`<details><summary><b>${s[`q${i}`]}</b></summary>`, "", s[`a${i}`], "", `</details>`, "");
  L.push(`## ${r.build}`, "", r.build_d, "", "```sh", `git clone ${gh}`, "cd whycrash", "cargo test", "cargo run --release -- --demo", "```", "", `${r.tests_d} \`cargo install --git ${gh}\``, "");
  L.push(`## ${r.translate}`, "", fix(r.translate_d), "", `## ${r.license}`, "", fix(r.license_d), "", `<sub>${r.disclaimer}</sub>`, "");
  return L.join("\n");
}

fs.mkdirSync(path.join(root, "i18n"), { recursive: true });
for (const lang of Object.keys(SITE)) {
  if (!R[lang]) throw new Error("missing README strings for " + lang);
  const file = lang === "en" ? "README.md" : `i18n/README.${lang}.md`;
  fs.writeFileSync(path.join(root, file), readme(lang));
  console.log("wrote", file);
}
