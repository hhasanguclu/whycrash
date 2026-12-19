<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### Por que meu PC travou?

O WhyCrash lê os logs de eventos e os despejos de falha do Windows e explica em linguagem simples telas azuis, desligamentos repentinos, travamentos e falhas de programas, com passos claros para resolver.

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português** · [Русский](README.ru.md) · [简体中文](README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[Baixar para Windows](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Site](https://hhasanguclu.github.io/whycrash/?lang=pt)

<img src="../assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## O que ele encontra

- **Telas azuis decifradas.** Cada código de parada (como VIDEO_TDR_FAILURE ou IRQL_NOT_LESS_OR_EQUAL) é explicado em palavras simples, com a causa provável e o que fazer.
- **Desligamentos e travamentos.** Diferencia uma queda de energia de um PC travado desligado pelo botão, e aponta os suspeitos de sempre.
- **Problemas no driver de vídeo.** Junta reinícios do driver de vídeo, telas azuis gráficas e falhas de jogos em uma única descoberta, e diz o fabricante: NVIDIA, AMD ou Intel.
- **Falhas de apps que se repetem.** Agrupa falhas por programa e por módulo, e percebe quando muitos programas falham no mesmo lugar, sinal de um problema geral.
- **Alertas antecipados de hardware.** Mostra erros de hardware corrigidos (WHEA) e erros de disco antes que virem falhas ou perda de arquivos.
- **Um relatório para compartilhar.** Salve ou copie um relatório de texto limpo para enviar a um amigo, fórum ou assistência técnica. Há saída JSON para scripts.

## Como funciona

1. **Baixe e execute.** Baixe o whycrash.exe e dê dois cliques, ou execute pelo Windows Terminal. Não precisa instalar.
2. **Só lê, nunca altera.** O WhyCrash lê os logs Sistema e Aplicativo e os cabeçalhos dos arquivos de despejo. Não altera nada e não envia nada.
3. **Leia as descobertas.** Os padrões mais graves aparecem primeiro. Abra um para ver o que aconteceu, a causa provável e os passos numerados para resolver.

## Baixar

Baixe o whycrash.exe mais recente para Windows 10 ou 11 de 64 bits. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Todas as versões](https://github.com/hhasanguclu/whycrash/releases)

> O Windows SmartScreen pode alertar sobre um programa novo sem assinatura. Clique em "Mais informações" e depois em "Executar assim mesmo". O código é público e cada versão é compilada pelo GitHub Actions.

## Uso

```bat
whycrash                          :: abrir a visualização interativa
whycrash --demo                   :: testar com dados de exemplo
whycrash report --days 90 --lang tr  :: gerar um relatório dos últimos 90 dias, em turco
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON para scripts, ASCII puro para consoles antigos
```

## Teclas

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | Mover na lista |
| <kbd>Enter</kbd> | Abrir detalhes |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Trocar de tela |
| <kbd>P</kbd> | Período: 7, 30, 90, 365 dias |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Filtrar eventos |
| <kbd>/</kbd> | Buscar |
| <kbd>E</kbd> · <kbd>C</kbd> | Salvar ou copiar o relatório |
| <kbd>L</kbd> | Idioma |
| <kbd>?</kbd> · <kbd>Q</kbd> | Ajuda · Sair |

## Capturas de tela

<table><tr><td><img src="../assets/en-events.svg" alt="Eventos"></td><td><img src="../assets/en-detail.svg" alt="Detalhes"></td></tr></table>

## O que ele lê

- **Log do sistema:** telas azuis (Kernel-Power 41, BugCheck 1001), desligamentos repentinos, reinícios do driver de vídeo (4101), erros de hardware (WHEA-Logger), erros de disco e do sistema de arquivos.
- **Log de aplicativos:** falhas de programas (1000), falhas do .NET (1026) e programas travados (1002).
- **Despejos de falha:** só o cabeçalho dos arquivos em `C:\Windows\Minidump` (código de parada e parâmetros). Ler esses arquivos exige permissão de administrador; todo o resto funciona sem ela.

## Privacidade

O WhyCrash funciona totalmente offline. Ele nunca se conecta à internet, nunca altera o sistema e nunca coleta dados. Um relatório só é salvo quando você pressiona E.

## Perguntas

<details><summary><b>É seguro executar?</b></summary>

Sim. O WhyCrash só lê logs. Ele não instala drivers, não muda configurações, não limpa o registro e não se conecta à internet.

</details>

<details><summary><b>Preciso de permissão de administrador?</b></summary>

Não. Sem ela o WhyCrash ainda lê os logs de eventos. Com ela, também pode ler os arquivos de despejo para mais detalhes.

</details>

<details><summary><b>Ele vai consertar meu PC?</b></summary>

Ele diz o que deu errado e o que fazer, passo a passo. Você decide cada mudança.

</details>

<details><summary><b>Quais idiomas são suportados?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский e 简体中文. O WhyCrash segue o idioma do Windows; pressione L para trocar.

</details>

<details><summary><b>A janela parece quebrada. O que faço?</b></summary>

Use o Windows Terminal para o melhor resultado. Em consoles ou fontes antigas, inicie com --ascii.

</details>

## Compilar a partir do código

Você precisa do [Rust](https://rustup.rs) 1.88 ou mais recente.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Os testes e a demonstração rodam em qualquer sistema; ler logs reais exige Windows. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Ajude a traduzir

Todos os textos ficam em um arquivo por idioma em [`locales/`](../locales). Copie `en.toml`, traduza os valores, adicione o idioma em `LANGS` no `src/i18n.rs` e rode `cargo test`: os testes conferem se todas as chaves e marcadores estão presentes.

## Licença

MIT. Veja [LICENSE](../LICENSE).

<sub>O WhyCrash é um projeto independente e não tem relação com a Microsoft.</sub>
