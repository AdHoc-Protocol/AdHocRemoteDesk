# Languages of the page

English (`en.ts`) is the source. Each other language is one file with the same keys, typed `Texts`: a missing key does not compile.
At run time a key that is empty or missing shows the English text.

## Add a language

1. Copy `zh-CN.ts` to `xx.ts` (`xx` = the code: `ja`, `ko`, `de`, `fr`, `es`, `pt`, `it`, `zh-TW`). Rename the export (`export const xx: Texts`).
2. Translate every value. Keep the keys and the `{placeholders}`.
3. Add one line to `LOCALES` in `locales.ts`: `{ code, name, tag, texts }`.
   - `name`: the language in itself (`日本語`, `Deutsch`). The selector shows it.
   - `tag`: the BCP 47 tag for `<html lang>`: `ja`, `ko`, `de`, `fr`, `es`, `pt`, `it`, `zh-Hant`.
4. `cd viewer && npm run build && npm test`. The selector, the detection and the tests read `LOCALES`: nothing else to change.

Detection (`pick` in `index.ts`) needs no change for these codes: `zh-TW`/`zh-HK`/`zh-MO`/`zh-Hant` go to `zh-TW`, other `zh` to `zh-CN`,
`pt-BR` and `pt-PT` to `pt`. A Chinese the page lacks falls to the other Chinese.

## Rules

- One term for one concept: use `glossary.md`, and add a term there when you choose a new one.
- Keep `{placeholders}` exactly (same names, same count). Move them where the grammar needs them.
- Keep brand and technical words as they are: AdHoc RemoteDesk, AdHoc Relay, adhoc-remotedesk (the program), STUN, ICE, NAT, QR, H.265,
  UPnP, Wi-Fi, Wake-on-LAN, mDNS, UAC, Windows, and the key names Ctrl, Alt, Win, Esc, F1-F12, F2, Del, Enter.
- A count has two keys: `x_one` and `x_other`. The page picks by the plural rules of the language (`Intl.PluralRules`). A language with one
  form (ja, ko, zh) writes the same text in both. A language with other forms (fr, es, pt, it, de) uses `one` for 1 (fr: also 0).
- Short strings stay short: toolbar buttons, menu items and the tooltips of the file panel sit in a drawer 350 px wide. Do not make a
  label much longer than the English one. Long texts (hints, `...Title`) may wrap.
- `\n` at the start of a text is a line break: keep it. A leading space (` Attempts left: {n}.`) joins the text to the one before it:
  keep it where the language writes a space there.
- Remote strings are data and are never translated: file and folder names, the name of the remote computer, the displays, the error
  text of the browser. Only the words around them are here.
- Do not translate what the program of the remote computer prints in its own console (`adhoc-remotedesk`: its menu of the four ways).
  The diagram shows that console in English on purpose.
- `{n} ms`, `Mbit/s`, `fps` and `{n}%` are units: translate only where the language has its own usual word (zh: 帧/秒).
- Quotes `“ ”` and the ellipsis `…`: use the ones of the language.

## Where a text is shown

Prefix of the key tells: `panel*`, `browse*`, `name*`, `delete*`, `change*` - the file panel; `way*`, `scene*`, `mid*`, `rem*`, `hint*` - the
start page and its diagram; `note*` - the log under the diagram; `why*`, `direct*` - the direct connection; others - the bar and the menu of
the desk. The texts of viewer.html are set by `data-i18n` attributes: `[data-i18n]` (text), `-title`, `-placeholder`, `-aria`.
