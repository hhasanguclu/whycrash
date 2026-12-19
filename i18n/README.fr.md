<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### Pourquoi mon PC a-t-il planté ?

WhyCrash lit vos journaux d'événements et vidages Windows, puis explique simplement les écrans bleus, les arrêts brutaux, les blocages et les plantages d'applications, avec des étapes claires pour les corriger.

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Français** · [Português](README.pt.md) · [Русский](README.ru.md) · [简体中文](README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[Télécharger pour Windows](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Site web](https://hhasanguclu.github.io/whycrash/?lang=fr)

<img src="../assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## Ce qu'il trouve

- **Écrans bleus décodés.** Chaque code d'arrêt (comme VIDEO_TDR_FAILURE ou IRQL_NOT_LESS_OR_EQUAL) est expliqué simplement, avec sa cause probable et quoi faire.
- **Arrêts brutaux et blocages.** Distingue une coupure de courant d'un PC figé éteint avec le bouton d'alimentation, et désigne les suspects habituels.
- **Problèmes de pilote graphique.** Réunit réinitialisations du pilote graphique, écrans bleus graphiques et plantages de jeux en un seul constat, et nomme le fabricant : NVIDIA, AMD ou Intel.
- **Plantages répétés.** Regroupe les plantages par programme et par module fautif, et repère quand beaucoup de programmes échouent au même endroit, signe d'un problème général.
- **Alertes matérielles précoces.** Montre les erreurs matérielles corrigées (WHEA) et les erreurs de disque avant qu'elles ne causent plantages ou pertes de fichiers.
- **Un rapport à partager.** Enregistrez ou copiez un rapport texte propre pour un ami, un forum ou un réparateur. Une sortie JSON existe pour les scripts.

## Fonctionnement

1. **Téléchargez et lancez.** Téléchargez whycrash.exe et double-cliquez dessus, ou lancez-le depuis Windows Terminal. Rien à installer.
2. **Il lit, il ne modifie jamais.** WhyCrash lit les journaux Système et Application et les en-têtes des fichiers de vidage. Il ne modifie rien et n'envoie rien.
3. **Lisez les constats.** Les problèmes les plus graves apparaissent en premier. Ouvrez-en un pour voir ce qui s'est passé, la cause probable et les étapes numérotées.

## Télécharger

Téléchargez le dernier whycrash.exe pour Windows 10 ou 11 64 bits. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Toutes les versions](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen peut avertir à propos d'un nouveau programme non signé. Cliquez sur "Informations complémentaires" puis "Exécuter quand même". Le code source est public et chaque version est compilée par GitHub Actions.

## Utilisation

```bat
whycrash                          :: ouvrir la vue interactive
whycrash --demo                   :: essayer avec des données d'exemple
whycrash report --days 90 --lang tr  :: afficher un rapport des 90 derniers jours, en turc
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON pour les scripts, ASCII pur pour les vieilles consoles
```

## Touches

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | Naviguer dans une liste |
| <kbd>Enter</kbd> | Ouvrir les détails |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Changer d'écran |
| <kbd>P</kbd> | Période : 7, 30, 90, 365 jours |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Filtrer les événements |
| <kbd>/</kbd> | Chercher |
| <kbd>E</kbd> · <kbd>C</kbd> | Enregistrer ou copier le rapport |
| <kbd>L</kbd> | Langue |
| <kbd>?</kbd> · <kbd>Q</kbd> | Aide · Quitter |

## Captures d'écran

<table><tr><td><img src="../assets/en-events.svg" alt="Événements"></td><td><img src="../assets/en-detail.svg" alt="Détails"></td></tr></table>

## Ce qu'il lit

- **Journal Système :** écrans bleus (Kernel-Power 41, BugCheck 1001), arrêts brutaux, réinitialisations du pilote graphique (4101), erreurs matérielles (WHEA-Logger), erreurs de disque et de système de fichiers.
- **Journal Application :** plantages de programmes (1000), plantages .NET (1026) et programmes qui ne répondent plus (1002).
- **Fichiers de vidage :** uniquement l'en-tête des fichiers de `C:\Windows\Minidump` (code d'arrêt et paramètres). Il faut des droits d'administrateur pour les lire ; tout le reste fonctionne sans.

## Confidentialité

WhyCrash fonctionne entièrement hors ligne. Il ne se connecte jamais à internet, ne modifie jamais votre système et ne collecte aucune donnée. Un rapport n'est enregistré que si vous appuyez sur E.

## Questions

<details><summary><b>Est-ce sans risque ?</b></summary>

Oui. WhyCrash ne fait que lire des journaux. Il n'installe pas de pilotes, ne modifie aucun réglage, ne nettoie pas le registre et ne se connecte pas à internet.

</details>

<details><summary><b>Faut-il des droits d'administrateur ?</b></summary>

Non. Sans eux, WhyCrash lit quand même les journaux d'événements. Avec eux, il peut aussi lire les fichiers de vidage pour plus de détails.

</details>

<details><summary><b>Va-t-il réparer mon PC ?</b></summary>

Il vous dit ce qui n'a pas marché et quoi faire, étape par étape. Vous gardez la main sur chaque changement.

</details>

<details><summary><b>Quelles langues sont disponibles ?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский et 简体中文. WhyCrash suit la langue de Windows ; appuyez sur L pour changer.

</details>

<details><summary><b>La fenêtre s'affiche mal. Que faire ?</b></summary>

Utilisez Windows Terminal pour un meilleur résultat. Avec une vieille console ou police, lancez-le avec --ascii.

</details>

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs) 1.88 ou plus récent.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Les tests et la démo tournent sur tout système ; lire de vrais journaux nécessite Windows. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Aider à traduire

Tous les textes sont dans un fichier par langue dans [`locales/`](../locales). Copiez `en.toml`, traduisez les valeurs, ajoutez la langue à `LANGS` dans `src/i18n.rs` et lancez `cargo test` : les tests vérifient que chaque clé et chaque variable sont présentes.

## Licence

MIT. Voir [LICENSE](../LICENSE).

<sub>WhyCrash est un projet indépendant, sans lien avec Microsoft.</sub>
