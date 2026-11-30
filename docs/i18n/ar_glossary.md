# Arabic glossary (ar)

Shared terms for every Arabic translation batch of `crates/phoenix-app/locales/ar.yml`. Modern Standard Arabic, neutral tone, second person singular. Latin digits (1, 2, 3) everywhere. Brand and product names stay in Latin script: Discord, Phoenix, Nitro, GitHub.

| English | Arabic | Notes |
|---|---|---|
| server | خادم (pl. خوادم) | |
| channel | قناة (pl. قنوات) | |
| text channel / voice channel | قناة نصية / قناة صوتية | |
| category | فئة | channel category |
| thread | موضوع (pl. مواضيع) | |
| forum post | منشور | |
| message | رسالة (pl. رسائل) | |
| direct message (DM) | رسالة مباشرة | |
| group DM | رسالة جماعية | |
| mention | إشارة | "@mentions" = إشارات @ |
| role | دور (pl. أدوار) | |
| member | عضو (pl. أعضاء) | |
| friend | صديق | |
| user | مستخدم | |
| profile | الملف الشخصي | |
| nickname | لقب | |
| mute / unmute | كتم / إلغاء الكتم | |
| block / ignore | حظر / تجاهل | |
| pin / unpin | تثبيت / إلغاء التثبيت | |
| invite | دعوة | |
| settings | الإعدادات | |
| notifications | الإشعارات | |
| status | الحالة | online متصل, idle خامل, do not disturb عدم الإزعاج, invisible غير مرئي, offline غير متصل |
| boost | تعزيز | |
| emoji / sticker | الرموز التعبيرية / ملصق | |
| soundboard | لوحة الأصوات | |
| slowmode | الوضع البطيء | |
| spoiler | حرق | review |
| app / bot | تطبيق / بوت | |
| ID | معرّف | "Copy Channel ID" = نسخ معرّف القناة |
| upload | رفع | |
| theme | السمة | dark داكن, light فاتح |
| Developer Mode | وضع المطوّر | |
| Multi-Factor Authentication | المصادقة متعددة العوامل | |

## Rules for translators
- Keep every `{placeholder}` exactly as in English; the unit test `arabic_keys_exist_and_keep_placeholders` fails otherwise.
- Keep `[bracketed]` link spans and `\n` line breaks.
- Mark a line you are unsure of with ` # review` after the closing quote.
- One batch of about 500 keys per branch; check coverage with `python3 scripts/i18n/coverage.py ar` and list the next keys with `python3 scripts/i18n/export_en.py ar --prefix <zone>.`.
