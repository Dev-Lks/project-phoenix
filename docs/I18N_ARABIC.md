# Arabe dans l'interface de Phoenix : plan

Étude du 30/11/2026 (demande de l'utilisateur, hors du périmètre 1:1). Aucun code modifié.

## 1. L'i18n de Phoenix aujourd'hui

- Module `crates/phoenix-app/src/i18n/` : `mod.rs` (table active, `t!`), `languages.rs` (liste `LANGUAGES`, `normalize`, `supported_code`), `remote.rs` (chargement des traductions Discord), `messages.rs` + `intl.rs` (rendu des AST ICU du client), `locales/intl.txt` (règles de pluriel/format par langue).
- Deux sources de chaînes :
  1. `locales/en.yml` et `locales/fr.yml` (6471 lignes chacun, `clé: "valeur"`, `include_str!`). Seules ces deux langues existent localement.
  2. `locales/discord.yml` (4197 clés) : correspondance clé Phoenix → hash intl du client. Au runtime, `remote.rs` lit le bundle `web.*.js` du cache Discord local, trouve le `createLoader({...},"en-US")`, en déduit le chunk de la langue, le lit depuis le cache ou le télécharge (`discord.com/assets/<hash>.js`), puis garde le résultat dans `~/.cache/discord-phoenix/i18n/<code>.json`. Rien n'est committé.
- Paramètres > Langue : la liste vient de `LANGUAGES` (31 langues, ordre et noms natifs du client). Choisir une langue envoie `SettingsPatch::Locale(code)`, puis `set_locale`.
- Repli : chaîne du chunk Discord de la langue → `fr.yml` si la langue est `fr` → `en.yml` → la clé. Langue inconnue → `en-US`. `PHOENIX_LOCALE` force une langue (rendus).

## 2. Le client officiel livre-t-il l'arabe ?

Non. Vérifié dans `~/.config/discord/Cache/Cache_Data` :
- le `createLoader` du bundle liste 30 langues : bg cs da de el en-GB es-419 es-ES fi fr hi hr hu it ja ko lt nl no pl pt-BR ro ru sv-SE th tr uk vi zh-CN zh-TW en-US. Pas de `ar`, donc aucun chunk de chaînes arabes, ni en cache ni sur le CDN.
- le client déclare bien `{"englishName":"Arabic","code":"ar","enabled":false,"enabledAPI":true}` (même chose pour `he`, `id`, `pt-PT`, `sk`). L'API accepte donc `locale: "ar"` dans les réglages, mais le client ne l'affiche pas.

Conséquence : on ne peut pas charger l'arabe comme les autres langues. Il faut une traduction propre au projet, comme `fr.yml`. Ce texte est à nous (pas un asset du client), il peut donc être committé : `locales/ar.yml` pour les clés locales, et un `locales/ar-discord.yml` (clé Phoenix → texte arabe) pour remplacer les 4197 chaînes que les autres langues prennent dans le chunk Discord. Point à faire valider par l'utilisateur : c'est un écart assumé avec le 1:1 (le client n'a pas d'arabe), et une langue que Discord n'a pas activée dans sa liste.

## 3. RTL

Existant :
- Le shaping arabe (ligatures, formes contextuelles) est fait par le moteur de texte de la plateforme dans GPUI. Les bios RTL s'affichent déjà correctement.
- `ui/bidi.rs` (crate `unicode-bidi` 0.3) : niveaux bidi par segment et réordonnancement des lignes mixtes (bio du profil, `message_ext.rs`, `emoji_text.rs`). `profile_bio::is_rtl_char` détecte le RTL.
- GPUI a `TextAlign::{Left, Center, Right}`. Il n'a aucune notion de direction de mise en page : pas de `dir="rtl"`, pas de `start/end` logiques. Le flex `row` va toujours de gauche à droite.
- Polices : la chaîne de repli (`fonts/fallback.rs`, Noto Sans puis Helvetica/Arial) ne cite pas de police arabe. Sur ce PC, fontconfig fournit Noto Sans Arabic, mais rien ne le garantit ailleurs (Windows : Segoe UI couvre l'arabe ; macOS : Geeza Pro).

Mise en miroir complète (ce qu'il faudrait) :
- un état global `is_rtl()` lu par les vues ;
- inverser les `flex_row` structurants (rail des serveurs et liste des salons à droite, panneau des membres à gauche), ou un helper `row_dir()` ;
- remplacer les `.left/.right/pl/pr/ml/mr` par des équivalents logiques : environ 1500 appels dans `crates/phoenix-app/src` ;
- retourner les icônes directionnelles (flèches, chevrons, « répondre ») et pas les autres (logos, lecture) ;
- positionnement des popouts, menus et infobulles (ancrage gauche/droite) ;
- champ de saisie : curseur, sélection et flèches en RTL dans l'éditeur.

## 4. Étapes, effort, risques

| Étape | Contenu | Effort |
|---|---|---|
| 0 | Ajouter `ar` à `LANGUAGES` (nom « العربية »), `remote.rs` ne cherche pas de chunk pour `ar`, règles de pluriel arabes (6 formes) dans `intl.txt` | 0,5 j |
| 1 | Traduire `en.yml` (6471 lignes) et les 4197 chaînes Discord en `ar.yml` / `ar-discord.yml`, avec placeholders et pluriels ICU vérifiés par un test | 3 à 5 j d'agent, plus relecture par un arabophone (indispensable) |
| 2 | Premier pas RTL minimal : `text_align(Right)` sur les textes de l'UI quand la langue est RTL, base bidi RTL pour les chaînes traduites, police arabe ajoutée à la chaîne de repli | 1 à 2 j |
| 3 | Miroir complet (layout, icônes, popouts, éditeur) | 2 à 4 semaines, touche presque toutes les vues ; conflits avec les autres agents |

Recommandation : étapes 0 à 2 d'abord. L'UI reste dans le sens gauche-droite, mais le texte est en arabe, aligné à droite et bien façonné. L'étape 3 viendra après la phase 1:1 et la modularisation (ordre des phases du projet), sinon elle casse les comparaisons pixel avec le client.

Risques :
- couverture des glyphes : sans police arabe dans la chaîne de repli, des carrés vides apparaissent sur certaines machines ; tester sous Windows et macOS ;
- shaping : correct via le moteur de la plateforme, mais à vérifier quand un texte arabe est découpé en plusieurs runs (gras, mentions, emoji), car la jonction des lettres peut casser à la frontière ;
- chiffres : Discord formate avec `Intl` ; en `ar` les chiffres indo-arabes (٠١٢) sont la norme d'ICU. Choisir un comportement (chiffres latins comme beaucoup d'apps, ou `ar-u-nu-arab`) et l'appliquer aux dates, compteurs et heures ;
- textes mixtes (pseudos latins, liens, code) dans des chaînes arabes : passer par `bidi.rs` sinon l'ordre est faux ;
- qualité de traduction : une traduction automatique non relue serait visible du public ;
- l'API garde `enabled:false` pour `ar` : envoyer `locale: "ar"` dans les réglages synchronisés pourrait surprendre le client officiel. Option plus sûre : garder la langue arabe comme réglage local de Phoenix, non synchronisé.

## 5. Étape 1 prête à déléguer (traduction propre au projet)

Décision : l'arabe est une locale propre à Phoenix, traduite depuis l'en-US, committée.

Extraction et couverture :
1. Script `scripts/i18n/export_en.py` : produit `locales/ar.yml` avec toutes les clés de `en.yml` plus les 4197 clés de `discord.yml`, la valeur source en-US étant tirée de `~/.cache/discord-phoenix/i18n/en-US.json` (ou du chunk en-US du cache) rendue en texte ICU. Une clé absente de `ar.yml` retombe sur l'anglais : la couverture peut donc monter par paliers.
2. `i18n/mod.rs` : une table locale `ar` (comme `fr.yml`), consultée avant le repli anglais ; pour `ar`, les clés de `discord.yml` sont lues dans `ar.yml` au lieu d'un chunk distant.
3. Test unitaire : mêmes placeholders `{x}` et mêmes arguments ICU que la source pour chaque clé traduite ; aucune clé en double (le fichier sera en `merge=union` comme en/fr dans `.gitattributes`).
4. `scripts/i18n/coverage.py ar` : pourcentage de clés traduites, liste des manquantes ; chiffre à citer dans les PR.

Flux de traduction :
- premier jet par lots de ~500 clés (une branche par lot pour limiter les conflits), en commençant par ce qui se voit le plus : barre latérale, chat, menus contextuels, Paramètres > Mon compte et Langue ;
- chaque lot ouvre une PR avec le diff de `ar.yml` lisible tel quel, pour que les contributeurs arabophones du serveur du projet relisent ligne à ligne ; marquer `# review` les chaînes douteuses dans le fichier de traduction (fichier de données, pas du code) ;
- un glossaire `docs/i18n/ar_glossary.md` (serveur, salon, fil, mention, rôle…) pour garder la cohérence entre lots.

Brief agent (étape 0 + 1, premier lot) : ajouter `ar` à `LANGUAGES` après `ko` ou à la place alphabétique du client, `remote::ensure_loaded` ignore `ar`, pluriels arabes dans `intl.txt`, scripts d'export et de couverture, test des placeholders, premier lot de traduction (~500 clés visibles), base bidi RTL des chaînes quand `locale()=="ar"`, `text_align(Right)` sur les libellés de l'UI, `Noto Sans Arabic` ajouté à la chaîne de repli. Preuve : rendu `PHOENIX_LOCALE=ar` (démo) de la liste des salons et des Paramètres, avant/après.

## 6. État (30/11/2026)

- Étapes 0 et 2 faites : `ar` (« العربية ») en fin de `LANGUAGES`, marqué `LOCAL_ONLY` ; `remote.rs` ne cherche aucun chunk pour `ar` ; bloc `@ar` dans `intl.txt` (6 formes de pluriel CLDR, `dir rtl`, chiffres latins, mois et jours en arabe) ; `Noto Sans Arabic` / Geeza Pro / Segoe UI en tête de la chaîne de repli pour `ar` ; `fonts::ui_root` aligne le texte à droite quand la langue est RTL. Pas de miroir de mise en page (étape 3 hors périmètre).
- Réglage local : choisir l'arabe dans Paramètres > Langue écrit `locale_local` dans le dossier de config de Phoenix et n'envoie rien à Discord ; `set_locale` respecte ce choix même quand les réglages synchronisés arrivent. Choisir une autre langue efface le fichier et synchronise normalement.
- Étape 1, premier lot : 682 clés (barre latérale, accueil des MP, amis, actions de message, chat, menus contextuels, Paramètres > Compte, Appareils, MFA, Langue, en-têtes, membres, dates), soit 10,5 % de `en.yml`. Les clés `discord.yml` sont lues dans `ar.yml` puis `en.yml` (pas de `ar-discord.yml` séparé : `en.yml` contient déjà 4193 des 4197 clés). Couverture : `python3 scripts/i18n/coverage.py ar` ; clés suivantes : `python3 scripts/i18n/export_en.py ar --prefix <zone>.`.
- Tests : clés connues de `en.yml`, mêmes placeholders, pas de doublon, marqueur `# review` retiré de la valeur, repli anglais, pluriels arabes.
- Le marqueur RLM de base bidi n'est pas ajouté aux chaînes : l'alignement à droite suffit pour ce premier pas, et un caractère invisible dans les chaînes casserait les comparaisons de texte existantes.
- 30/11 17 h 30 : l'alignement à droite global (`fonts::ui_root`) est retiré : il alignait aussi à droite le contenu des messages en anglais (rendu démo de l'accueil MP). L'alignement doit se faire libellé par libellé, à l'étape suivante. Autre écart vu : le placeholder « مراسلة @Wumpus » sort dans le mauvais ordre (« Wumpus@ ») car le champ de saisie n'applique pas la base bidi RTL.
- 30/11 soir : `ui::bidi::label` corrige l'affichage des libellés traduits quand la langue est RTL et que le texte commence par un caractère arabe. Le shaper réordonne en base RTL mais ne miroite pas les parenthèses, et il détache le `@` du nom : `label` miroite les parenthèses de niveau impair et place la ponctuation collée devant un mot latin après celui-ci, sans aucun caractère invisible. Il s'applique au placeholder du composer et au marqueur « (معدّلة) ». `ui::bidi::align` aligne à droite un libellé traduit (lignes de l'accueil MP, en-tête « الرسائل المباشرة », navigation des Paramètres), jamais le contenu des messages ni les noms de salon. Aucun effet hors `ar`. Le placeholder de recherche de l'en-tête passe par la clé `search.placeholder_in`. Couverture : 975 clés (15,0 %) : activité, profil, recherche, en-tête de serveur, menus de message, fils, accessibilité de la barre latérale.
- 30/11 nuit : la bannière de découverte en arabe est rendue en deux éléments (texte, lien souligné) dans une rangée inversée : le soulignement par plage d'octets traversait la ligne réordonnée. Les statuts d'activité (« Playing … », etc.) passent par les clés `activity.*_n` dans `convert.rs` et dans les données de démo. Les titres de catégorie (« Text Channels ») sont des noms de serveur, jamais traduits. Messages système traduits sauf les fragments concaténés autour d'un nom (`sys.pin_*`, `sys.join*`, `sys.call*`, `sys.thread_*`, `sys.recipient_*`), qui demandent un rendu bidi par pièces. Couverture : 1165 clés (17,9 %).
- 30/11 nuit (lot 5) : messages système en arabe rendus par pièces avec `item_levels`/`nest` en base RTL (rangée inversée, noms latins regroupés en LTR, espaces conservés) ; le lien « اعرف المزيد » de la bannière est souligné par une bordure au lieu du soulignement de texte, mal placé après réordonnancement. Menus et modales (comptes, appel, statut, favoris, dossiers, transfert, nettoyage des MP de groupe, partage d'écran, ignorer, invitations, liens, surnoms, sondages) traduits. Couverture : 1396 clés (21,5 %).
- 30/11 nuit (lot 6) : en arabe, la ponctuation finale d'un mot de message système devient sa propre pièce (`split_punct`) pour tomber du bon côté. Traduits : descriptions des paramètres de salon, connexion et sanctions, sous-pages du compte, astuces de démarrage, Centre familial. Couverture : 1661 clés (25,5 %).
- 30/11 nuit (lot 7) : le point final de la bannière de découverte est rendu comme pièce séparée en arabe. Paramètres du serveur traduits (vue d'ensemble, audit, bannissements, engagement, expressions, invitations, membres, profil, rôles, rôles liés, permissions). Couverture : 1990 clés (30,6 %).
- 30/11 nuit (lot 8) : onboarding (`obe.*`), journal d'audit, permissions restantes, accès et découverte du serveur, emplacements de ressources. Couverture : 2275 clés (35,0 %).
- 30/11 nuit (lot 9) : Paramètres du serveur, suite (`gs2.*`) : sécurité, AutoMod, filtres, intégrations, bannière et lien personnalisé, vanité, tag de serveur, modèles, statistiques, communauté, assistant d'onboarding. Couverture : 2571 clés (39,5 %).
- 30/11 nuit (lot 10) : fin de `gs2.*` (présence web, suppression du serveur, règles AutoMod) et première partie de `sp.*` (données et confidentialité, contenu et social, notifications, apparence, accessibilité, système, raccourcis). Le compte démo possède le serveur 101 pour prouver les Paramètres du serveur. Couverture : 2890 clés (44,4 %).
- 30/11 nuit (lot 11) : suite de `sp.*` (descriptions, raccourcis, activité, connexions, développeur, profils, voix et vidéo, apparence, Nitro, boosts, cadeaux) et sous-titre du profil de serveur. Couverture : 3164 clés (48,6 %).
- 30/11 nuit (lot 12) : rendus MCP du lot 11 (Voix et vidéo, éditeur de profil) : `voice.*` et `pe.*` traduits, sous-sections de la navigation des Paramètres alignées à droite. Couverture : 3346 clés (51,4 %).
- 30/11 nuit (lot 13) : menu du micro en arabe (« appareil - افتراضي النظام ») pour une troncature lisible, phrase d'aide de Voix et vidéo en rangée inversée avec point séparé ; fin de `sp.*` (abonnements, autorisations, facturation, sons). Couverture : 3505 clés environ.
- 30/11 nuit (lot 14) : `bidi::sentence` sépare la ponctuation finale des descriptions des Paramètres en arabe (rangée inversée). Traduits : barre d'actions de pièces jointes, appel, sondages, boîte de réception, forums. Couverture : 3685 clés (56,6 %).
- 30/11 nuit (lot 15) : scène (stage), invitations et cartes d'invitation, événements, clips et overlay, Nitro. Couverture : 3982 clés environ (61 %).
- 30/11 nuit (lot 16) : rendu MCP du lot 15 (modale d'invitation OK) ; traduits : salons et rôles (`community.*`), erreurs hors ligne, assistant Communauté (`com2.*`), boutique, quêtes. Couverture : 4209 clés environ.
- 30/11 nuit (lot 18) : compteurs de la carte d'invitation rendus mot par mot en arabe (`bidi::words`), le nombre disparaissait ; carte d'invitation de démo prouvée. Traduits : notifications, commandes slash, parcours d'adhésion. Couverture : environ 66 %.
- 30/11 nuit (lot 19) : espace rétabli entre nombre et mot dans les compteurs de la carte d'invitation ; `a11y.*` et libellés/sections de `cperm.*` traduits.
- 30/11 nuit (lot 20) : titres de section du profil passés par `bidi::label` (parenthèses de « ملاحظة (مرئية لك فقط) ») ; traduits : widgets du tableau (`board.*`), boosts, vue modération.
