# What Waraq changed

MailWaraq (بريد ورق) is a modified copy of MailCraft (https://github.com/UCSLabs/mailcraft),
Copyright (c) 2026 the MailCraft contributors, used under MIT OR Apache-2.0.
`LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` are unchanged.

Aaref Aburowais, Waraq Smart Solutions
عارف أبورويس، شركة ورق للحلول الذكية

Changes:

- Product name MailCraft to MailWaraq in the interface, translation catalogues, executables
  (`mailwaraq.exe`, `mailwaraq-cli.exe`) and Windows version information.
- Waraq icons and accent colour #243A8F. UCS Labs trademark files, upstream icons and the
  "Made by" row removed; the shared Waraq About window shows these notices on its licences page.
- Own data folder (`%APPDATA%\MailWaraq`), credential store service name, policy key and
  application id (`com.waraq.mailwaraq`).
- Upstream Microsoft application id, report relay address and release signing keys removed.
  The update check asks waraq-apps/mailwaraq; nothing is downloaded or installed by itself.
- Upstream CI workflows and project governance files removed; one Windows build workflow added.

Internal names, build variables and the mailbox file extension (`.mailwaraq`) carry the product name.
The bundled English word list is stored and embedded gzip-compressed; its words are unchanged.

Arabic: the interface's Arabic text is `crates/i18n/po/ar.po`; IBM Plex Sans Arabic is under the
SIL Open Font License (`assets/fonts/OFL-IBMPlexSansArabic.txt`); egui is vendored in `vendor/egui`
(MIT OR Apache-2.0).
