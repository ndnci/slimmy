<!-- cspell:ignore Français Español Italiano Português Türkçe Русский -->

# Translation guide

Slimmy speaks ten languages in every interface — the command line, the daemon's notifications,
the rescue tool and the desktop application:

| Tag | Language | Tag | Language |
| --- | --- | --- | --- |
| `en` | English (source and fallback) | `pt` | Português |
| `fr` | Français | `tr` | Türkçe |
| `de` | Deutsch | `ru` | Русский |
| `es` | Español | `zh` | 中文 (Simplified) |
| `it` | Italiano | `ja` | 日本語 |

All of them live in one place, `crates/slimmy-i18n/locales/`, as one
[Fluent](https://projectfluent.org/) file per language. They are compiled into the programs,
so a translation needs no separate installation.

## How the language is chosen

The first of these that names a supported language wins:

1. the `--lang` option (CLI and rescue tool);
2. the `SLIMMY_LANG` environment variable;
3. `general.language` in `config.toml`, unless it is `auto`;
4. the system locale: `LC_ALL`, `LC_MESSAGES`, `LANGUAGE`, then `LANG`.

Only the primary language is used: `fr_CA.UTF-8`, `pt-BR` and `zh_CN` give `fr`, `pt` and
`zh`. When nothing matches, Slimmy speaks English. A message missing in a language also falls
back to English, but the tests make sure that never happens in a release.

To see your work, run any program with the language forced:

```sh
SLIMMY_LANG=fr cargo run -p slimmy-cli -- --help
SLIMMY_LANG=ja cargo run -p slimmy-desktop
```

Use a [throwaway home directory](./development.md#running-without-touching-your-files) for
anything beyond `--help`.

## The rules of the catalogue

**English is the source.** A new message is added to `en.ftl` first, with the code that uses
it, then the same identifier is added to the nine other files in the same change.

**Identifiers are stable.** The code refers to messages by identifier (`help-compact`,
`error-busy`, `desk-cfg-automation-adopt-cold`). Never rename one without changing the code
and every language at once. Some identifiers are built from stable codes at run time —
`error-<code>`, `reason-<id>` and similar — so a message whose identifier you cannot find in
the code may still be in use: search for its prefix.

**Variables are kept exactly.** Text in `{ $braces }` is filled in by the program. A
translation uses the same variables as English, no more and no fewer, with the same names. It
may move them or use them in a plural selector.

**What the user types is never translated.** Command names, option names and configuration
keys — `slimmy optimize`, `--yes`, `automation.enabled` — stay as they are in every language.
So do product names: Slimmy, Docker, BuildKit, Coolify, FUSE, Btrfs, Zstandard.

**Say what happens, plainly.** Slimmy's messages are about people's files. Prefer clear,
calm wording over literal translation, keep the meaning exact, and never make an operation
sound safer or more final than the English does.

## Plurals

Messages that contain a count select a form with Fluent's plural categories. English has two:

```ftl
count-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
```

Use the categories your language has in the
[Unicode plural rules](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html),
not English's. Russian, for example, needs four:

```ftl
count-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
}
```

Chinese and Japanese have only `other`; a selector with just a default is fine. The variant
marked with `*` is the default and is required.

## Numbers, sizes and dates

Do not format numbers inside messages. The program formats them before passing them in, with
the conventions of each language: decimal separator, digit grouping (a narrow no-break space
in French, a no-break space in Russian), date order and separator. These are set once per
language in `crates/slimmy-i18n/src/lib.rs`. Size units (`unit-kib`, `unit-mib`...) are
messages like any other and can be translated where the language uses other symbols.

## The checks

```sh
cargo test -p slimmy-i18n
```

The tests refuse a change when:

* a file has a Fluent syntax error;
* a language lacks a message that English has, or has one English does not;
* a message uses different variables from the English one;
* a message does not format, or leaves a `{ $variable }` unfilled, in any language;
* plural forms, numbers, sizes, dates or durations do not follow the language.

The output lists every problem with its language and identifier, so one run shows everything
left to fix.

## Adding a language

1. Copy `en.ftl` to `<tag>.ftl` and translate every message.
2. Add the language to the `LANGUAGES` table in `crates/slimmy-i18n/src/lib.rs`, with its
   native name, decimal separator, digit grouping, date order and date separator.
3. Run `cargo test -p slimmy-i18n`.
4. Add the language to the tables of this page and of the README. The desktop settings and
   `--lang` take their list from `LANGUAGES` and need no change.

A new language is merged only complete. Open an issue first, so that someone who can review
the translation is found before the work starts.

## Fixing a translation

Wrong or awkward wording is a welcome contribution on its own. Change the message in the one
file, explain in the pull request what was wrong, and run the i18n tests.
