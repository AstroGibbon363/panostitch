# PanoStitch : manuel d'utilisation

*Autres langues : [English](manual_en.md) · [Česky](manual_cs.md) · [Deutsch](manual_de.md) · [Español](manual_es.md) · [Polski](manual_pl.md)*

PanoStitch est un programme de bureau pour la photographie de paysage et de
ciel nocturne, en quatre onglets : il assemble des photos qui se chevauchent en
un panorama, empile des images d'étoiles en un ciel peu bruité ou en filés
d'étoiles, finit une image (recadrage, étirement, couleurs, bruit) et crée des
vidéos timelapse. Il lit JPEG, TIFF, PNG, RAW d'appareil photo, FITS et XISF.
Chaque étape ne s'exécute que lorsque vous appuyez sur son bouton, et chaque
résultat peut être vérifié et corrigé avant de continuer.

**Nouveau ici ?** Lisez [Premiers pas](#1-premiers-pas), puis les chapitres de
l'onglet dont vous avez besoin. Dans le programme, **F1** ouvre le chapitre de
l'onglet où vous êtes.

Les commandes figurent dans ce manuel **en gras**, telles que vous les voyez à
l'écran en français. La langue de la fenêtre se change en haut à droite ; ce
manuel se trouve aussi dans le programme, sous **? Aide** (F1).

---

## Sommaire

**Le programme**

1. [Premiers pas](#1-premiers-pas)

**Assemblage de panoramas**

2. [L'onglet Panorama](#2-longlet-panorama)
3. [Démarrage rapide](#3-démarrage-rapide)
4. [Pas à pas](#4-pas-à-pas)
5. [Se déplacer dans la vue](#5-se-déplacer-dans-la-vue)
6. [Projections](#6-projections)
7. [Conseils pour de bons panoramas](#7-conseils-pour-de-bons-panoramas)

**Les autres onglets**

8. [Empilement d'étoiles](#8-empilement-détoiles)
9. [Post-traitement](#9-post-traitement)
10. [Timelapse](#10-timelapse)

**Pour tous les onglets**

11. [Fichiers RAW](#11-fichiers-raw)
12. [Fichiers FITS (astronomie)](#12-fichiers-fits-astronomie)
13. [Enregistrer](#13-enregistrer)
14. [Dépannage](#14-dépannage)
15. [Utilisation sans la fenêtre](#15-utilisation-sans-la-fenêtre)
16. [Fichiers](#16-fichiers)
17. [Questions fréquentes](#17-questions-fréquentes)

---

## 1. Premiers pas

### 1.1 Configuration requise

- **Rien à installer.** Le programme est un seul fichier, `panostitch`
  (`panostitch.exe` sous Windows, `PanoStitch.app` sous macOS), plus `panocli`, qui fait la même chose en
  ligne de commande, sans fenêtre (voir
  [Utilisation sans la fenêtre](#15-utilisation-sans-la-fenêtre)). Sous Linux, il faut un pilote graphique avec OpenGL et X11
  ou Wayland, comme sur tout bureau.
- **Les fichiers RAW** ne demandent rien de plus : un décodeur RAW est intégré.
  `dcraw_emu` de LibRaw, RawTherapee, darktable ou dcraw sont aussi utilisés
  s'ils sont installés (voir [Fichiers RAW](#11-fichiers-raw)).
- **Les fichiers FITS et XISF** ne demandent rien de plus.
- **Les boîtes de dialogue de fichiers** ne demandent rien sous Windows et
  macOS. Sous Linux, elles utilisent `zenity`, `kdialog` ou `yad`, selon ce qui
  est installé (la plupart des bureaux en ont un). Sans eux, tapez les chemins
  dans le champ de chemin.

Pour compiler le programme à partir du code source, il faut Rust
(<https://rustup.rs>) : `cargo build --release` produit
`target/release/panostitch`, `target/release/panocli` et
`target/release/panostack`.

### 1.2 Lancer le programme

Double-cliquez sur `panostitch`, ou lancez-le depuis un terminal :

```
panostitch
```

**Sous macOS**, le programme est `PanoStitch.app`, pour les Mac Apple Silicon
et Intel (vous pouvez le glisser dans Applications). Il n'est pas signé par
Apple, donc macOS refuse le premier lancement : ouvrez **Réglages Système →
Confidentialité et sécurité** et cliquez sur **Ouvrir quand même** (sous macOS
14 et antérieur : clic droit sur l'app, puis **Ouvrir**). Ou, une seule fois,
dans le Terminal : `xattr -dr com.apple.quarantine` suivi du dossier
décompressé. Depuis un terminal, lancez
`PanoStitch.app/Contents/MacOS/panostitch`.

Vous pouvez aussi indiquer des photos ou un fichier de projet à ouvrir tout de
suite :

```
panostitch ~/Images/pano/*.NEF
panostitch mon_pano.ppr
panostitch nuit.stackproj           # s'ouvre dans l'onglet Empilement d'étoiles
panostitch nuit.tlproj              # s'ouvre dans l'onglet Timelapse
```

- La fenêtre s'ouvre en une ou deux secondes. Si aucune n'apparaît, lancez le
  programme depuis un terminal : les messages d'erreur y sont affichés.
- Les tâches longues utilisent au plus 85 % des cœurs du processeur et laissent
  15 % de la mémoire libre, pour que l'ordinateur reste utilisable. Les photos
  sont chargées autant à la fois que la mémoire libre le permet : un
  ordinateur avec peu de mémoire en charge moins à la fois au lieu d'en
  manquer.

**Le premier démarrage** ouvre la **fenêtre d'accueil** : choisissez la langue
(l'anglais si vous n'en choisissez pas d'autre), l'apparence (sombre ou claire,
moderne ou classique) et ce que vous photographiez : **☀ Photos de jour** ou le
**★ Ciel nocturne**. Elle montre ensuite les onglets et comment commencer.
Décochez **Afficher au démarrage** et elle ne revient plus ; **Visite ▾** en
haut à droite la rouvre à tout moment. Chaque onglet a aussi une **courte
visite**, affichée à la première ouverture de l'onglet (on peut la désactiver
dedans) et depuis **Visite ▾ → Cet onglet**.

### 1.3 Les quatre onglets

| Onglet | Ce qu'il fait | Chapitres |
|---|---|---|
| **Assemblage de panoramas** | Assemble des photos qui se chevauchent en un panorama ou une mosaïque : paysages, villes, intérieurs, panoramas de la Voie lactée jusqu'au zénith, mosaïques au télescope. | [2–7](#2-longlet-panorama) |
| **Empilement d'étoiles (paysage / filés)** | Empile de nombreuses poses prises sur trépied ou au télescope : un ciel peu bruité au-dessus d'un paysage net, des filés d'étoiles, des images du ciel profond. Visible en mode Nuit. | [8](#8-empilement-détoiles) |
| **Post-traitement** | Les dernières étapes sur n'importe quelle image : tourner et recadrer, étirer des données linéaires, balance des blancs, lumière, courbes, couleur, bruit, ciel et premier plan séparément, enregistrement à la taille voulue. | [9](#9-post-traitement) |
| **Timelapse** | Crée une vidéo à partir d'une série d'images : un même rendu pour toutes, anti-scintillement et un mouvement de caméra doux. | [10](#10-timelapse) |

Les onglets se passent le travail : un empilement va au Post-traitement
(**✎ Utiliser dans Post-traitement**) ou dans un panorama comme un panneau
(**⇄ Utiliser dans l'Assemblage**) ; un panorama enregistré va au
Post-traitement (**✎ Post-traiter**) ; et le rendu du Post-traitement peut être
le point de départ de chaque image du timelapse.

### 1.4 La barre du haut

| Élément | Ce qu'il fait |
|---|---|
| **☀ Jour / ★ Nuit** | **Jour** ne montre que ce dont les photos de jour ont besoin (paysages, villes, intérieurs, timelapses de jour) et masque les outils pour le ciel nocturne : l'onglet Empilement d'étoiles, la résolution astrométrique (plate solving) et la grille du ciel, les modes d'affichage, l'étirement des données linéaires, le fond neutre, la réduction des étoiles, FITS / XISF et l'enregistrement linéaire. **Nuit** montre tout. Masquer ne change aucun réglage : ce qui est masqué continue de fonctionner comme réglé, et une ligne sous les commandes liste ces réglages utilisés (**★ Afficher (Nuit)** bascule). Des photos du ciel nocturne ouvertes en mode Jour proposent de basculer ; ouvrir un projet d'empilement passe en Nuit. **Dégradés par photo** est masqué aussi, et les photos JPEG et de téléphone reçoivent **Exposition automatique** à leur premier aperçu (décochez **au premier aperçu** à côté pour les garder telles que prises). |
| **Simple** | Omet les commandes avancées. Sans lui, chaque étape a une section repliée **Avancé ▸** avec les réglages rarement utiles : la lecture des RAW et les paramètres d'appariement (Panorama), les options d'empilement hors composition et zone du ciel, le recadrage en chiffres et les courbes (Post-traitement), le mouvement de caméra (Timelapse). Les valeurs masquées restent actives. Dans l'onglet Panorama, il omet aussi les groupes de pré-retouche, **✐ Masques d'image**, **Réinitialiser les décalages**, **Dégradés par photo** et **Focale (× auto)** (chacun revient tant qu'il sert), et en mode Nuit il étire de lui-même le premier aperçu. |
| **Apparence ▾** | **☼ Clair**, **☾ Sombre** ou **● Nuit rouge** : tout en nuances de rouge sur noir, les images aussi, pour garder les yeux habitués à l'obscurité quand on travaille dehors la nuit (seulement à l'écran : les fichiers enregistrés ne changent pas ; une image montre son canal rouge). **◆ Moderne** : commandes plus arrondies et plus aérées. **Couleur d'accent** : la couleur des boutons, de la sélection et des rails des curseurs, 8 au choix (le bleu est l'apparence d'avant) ; le fond reste clair ou sombre. **Couleurs des repères** : la couleur de la ligne d'horizon, des points clés et étoiles, des points appariés, de la photo sélectionnée, du cadre de recadrage, de la grille du ciel et des traces de satellites, 8 au choix pour chacun : 5 claires pour le ciel nocturne, 3 foncées pour les images claires ou surexposées (une ligne verte se voit mal sur une aurore verte ou de l'herbe) ; **↺ Comme avant** les remet. **Taille du texte** : le texte, les boutons et tout le reste de la fenêtre, de 80 à 200 %, aussi avec **Ctrl** et **+** ou **−** (**Ctrl+0** : retour à 100 %). Quand la barre du haut ne tient plus, elle prend deux lignes. **Sections affichées** : masquez les sections que vous n'utilisez pas (voir [Travailler confortablement](#15-travailler-confortablement)). |
| **Visite ▾** | La courte visite de l'onglet affiché et la fenêtre d'accueil. |
| **Langue** | Anglais, tchèque, allemand, espagnol, français ou polonais ; change aussitôt. Le journal du processus d'empilement reste en anglais. |
| **? Aide** (F1) | Ce manuel, avec sommaire, recherche, liens et Retour. F1 ouvre le chapitre de l'onglet affiché. |
| **Projets récents** | Les derniers projets ouverts ou enregistrés, de tout type ; un clic en ouvre un dans son onglet. |

Les choix sont gardés dans `ui.toml` dans le dossier des réglages :
`~/.config/panostitch` sous Linux, `~/Library/Application Support/panostitch`
sous macOS, `%APPDATA%\panostitch` sous Windows.

### 1.5 Travailler confortablement

- **Saisir des valeurs :** chaque curseur a une case numérique à côté.
  Cliquez dedans, tapez une valeur et appuyez sur **Entrée**. Un **double-clic** sur un curseur le ramène à sa valeur par défaut.
- **Masquer des sections :** clic droit sur le titre d'une section (p. ex.
  *Courbes* ou *Fisheye*), puis **Masquer cette section**. Une ligne à la fin de la
  colonne indique ce qui est masqué, avec **Afficher** à côté ; **Apparence ▾ →
  Sections affichées** les contient toutes. Les sections masquées continuent d'agir
  telles que réglées (• = quelque chose y est réglé). Les étapes numérotées du
  panorama, les étapes de l'empilement d'étoiles et les cadres d'enregistrement
  restent toujours.
- **Glisser-déposer :** déposez des images ou un dossier sur la fenêtre pour
  les ajouter à l'onglet affiché (le Post-traitement ouvre la première image).
  Un fichier de projet déposé s'ouvre dans son onglet.
- **Gardé d'une session à l'autre :** l'onglet où vous étiez, les réglages
  d'empilement, les réglages vidéo du timelapse et les réglages RAW de
  l'assemblage. Les fichiers, les masques et les rendus ne le sont pas ; un
  fichier de projet les garde.
- Les dialogues de fichiers s'ouvrent dans le dernier dossier utilisé. Après
  l'enregistrement, **Afficher dans le dossier** l'ouvre dans le gestionnaire de
  fichiers.
- **Fermer la fenêtre** demande d'abord confirmation si une tâche tourne ou si
  du travail n'est pas enregistré dans un fichier de projet.

---

## 2. L'onglet Panorama

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Ouvrir…] [Enreg.…]  │ [Image + points] [Correspondances]   │ 3 · Projection      │
│ Images               │ [Panorama] [Ajuster]                 │  projection, Focal, │
│  Ajouter Retirer ▲▼  │ Vue, Recadrer, Annuler…              │  Yaw, Pitch, Roll   │
│  champ de chemin     │                                      │ 4 · Composer        │
│  liste d'images      │                                      │  fusion, exposition,│
│  Référence,Préréglage│            vue principale            │  exposition auto,   │
│  Avancé ▸ (RAW)      │                                      │  égaliser, recadrer,│
│ 1 · Points clés      │                                      │  ← ↑ ↓ →            │
│ 2 · Appariement      │                                      │ 5 · Étirement (Nuit)│
│  Avancé ▸, Paire     │                                      │ format, taille      │
│                      │ ligne d'état (en rouge)              │ aperçu, enregistrer │
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Colonne de gauche :** ouvrir et enregistrer des projets, les images,
  l'image de **Référence** et un **Préréglage**, puis l'étape 1 (points clés) et
  l'étape 2 (appariement). La lecture des RAW (**RAW via**, **RAW en
  demi-taille**) et les paramètres d'appariement sont sous **Avancé ▸**.
- **Milieu :** la vue (**Image + points clés**, **Correspondances de la paire**,
  **Panorama**) avec les **superpositions**, **✂ Recadrer**, **✐ Masques
  d'image**, annuler (**↶**) et rétablir (**↷**). **Montrer ▾** contient ce qui
  est dessiné sur l'image (**▦ Grille**, **⊕ Grille du ciel** et ce qu'elle
  montre) et les boutons de zoom.
- **Colonne de droite :** l'étape 3 (projection), l'étape 4 (composer), l'étape 5
  (étirement ; en mode Nuit) et la taille du fichier. En dessous, le **cadre
  d'enregistrement** reste toujours visible : le format, une phrase sur ce que
  contiendra le fichier avec sa taille en pixels, **◐ Aperçu** et
  **⬇ Enregistrer le panorama…**.
- **Ligne d'état rouge** (sous la vue) : ce que fait le programme, les résultats
  et les messages d'erreur.

**▶ Exécuter toutes les étapes** fait les étapes 1 et 2 et l'aperçu d'un coup ;
les étapes numérotées servent à vérifier et corriger chaque partie. En mode
**Jour**, l'étirement, les modes d'affichage, la résolution astrométrique et
la grille du ciel sont masqués et FITS / XISF ne sont pas proposés ; **Simple**
omet aussi les sections **Avancé ▸**.

---

## 3. Démarrage rapide

**Panorama photo :**

1. Laissez **RAW en demi-taille** activé (colonne de gauche, **Avancé ▸**). C'est plus rapide et suffisant pour
   vérifier le résultat.
2. Choisissez un **Préréglage** adapté au sujet (voir [Préréglages](#40-préréglages)).
3. Tapez le dossier de vos photos dans le champ de chemin et appuyez sur
   **Entrée**, ou cliquez sur **Ajouter…** et sélectionnez les photos. **L'ordre
   n'a pas d'importance.**
4. Cliquez sur **Exécuter toutes les étapes** et attendez que la ligne d'état
   indique *Terminé*.
5. Choisissez une **projection** à droite : **cylindrique** pour une seule
   rangée, **sphérique** pour plusieurs rangées ou ce qui monte ou descend très
   loin. Cliquez sur **Exposition automatique** si c'est trop sombre, et
   ajustez **Tangage (°)** si l'horizon est courbé. Cliquez sur **Recadrage
   automatique** pour couper les bords irréguliers.
6. Cliquez sur **⬇ Enregistrer le panorama…**. Cliquez sur **⬇ Enregistrer le
   projet…** si vous voulez y revenir plus tard.

**Mosaïque de ciel profond à partir de fichiers FITS :**

1. Choisissez le préréglage **mosaïque de ciel profond**.
2. Chargez les tuiles FITS (empilées ou images seules). Elles sont étirées
   automatiquement pour l'affichage.
3. Cliquez sur **Exécuter toutes les étapes**, puis sur **Étirement
   automatique** pour adapter l'étirement à toute la mosaïque, et retouchez-le
   si vous voulez.
4. Enregistrez en **`.fits`** pour garder les données linéaires pour la suite
   du traitement, ou en **`.tif`** pour obtenir l'image étirée que vous voyez.

---

## 4. Pas à pas

**Saisir des valeurs :** chaque curseur a un champ numérique à côté. Cliquez
dans le champ, tapez une valeur et appuyez sur **Entrée**. La valeur s'aligne
sur le pas et la plage du curseur.

### 4.0 Préréglages

Le menu **Préréglage** (colonne de gauche, sous **Référence**) règle d'un coup tous
les paramètres d'appariement et de composition pour un type de sujet. Chaque
valeur peut encore être changée ensuite.

| Préréglage | Pour | Réglages principaux |
|---|---|---|
| **paysage de jour** | panoramas de jour, appareil tourné sur place | débruitage léger, homographie, cylindrique |
| **à main levée / téléphone / intérieur** | photos à main levée (téléphone, appareil sans trépied), intérieurs, objets proches | plus de coins, appariement plus souple qui tolère les petits décalages de la main, homographie, cylindrique |
| **astro / paysage de nuit** | ciels nocturnes, Voie lactée sur un paysage | fort débruitage, appariement plus souple, sphérique, seuil des coins plus haut (moins de faux coins dans le bruit). Luminosité : **Exposition automatique** ou **Exposition (EV)** ; les préréglages n'y touchent pas |
| **mosaïque de ciel profond** | mosaïques de champs stellaires au télescope, p. ex. FITS | peu de débruitage (les étoiles sont minuscules), modèle de similitude (décalage + rotation de champ), pas d'affinage, rectilinéaire ; utilisez **Étirement automatique** |
| **macro / microscope** | une lame ou une platine déplacée sous un appareil fixe | modèle de translation (les images ne font que se décaler), pas d'affinage, rectilinéaire |
| **scan / document plat** | cartes, tableaux, documents photographiés par morceaux | modèle affine, pas d'affinage, rectilinéaire |

Les photos en portrait sont redressées selon leur étiquette d'orientation (JPEG, TIFF et PNG de téléphones et d'appareils, comme les fichiers RAW), comme les montrent les autres programmes.

### 4.1 Images

**RAW via** et **RAW en demi-taille** sont sous **Avancé ▸** dans la colonne de gauche.

| Commande | Effet |
|---|---|
| **Ajouter…** | Ouvre une boîte de dialogue de fichiers. Vous pouvez choisir plusieurs fichiers (Ctrl/Maj-clic). |
| **Champ de chemin** | Tapez le chemin d'un fichier ou d'un **dossier** et appuyez sur Entrée. Un dossier charge toutes ses images, triées par nom. Les fichiers nommés `panorama…` (résultats précédents) sont ignorés. |
| **Liste des images** | Cliquez sur une image pour la sélectionner et l'afficher. **Ctrl-clic** ajoute ou retire une image de la sélection, **Maj-clic** sélectionne une plage et **Ctrl+A** (souris sur la liste) sélectionne tout. Faites défiler avec la molette. |
| **Retirer** | Retire les images sélectionnées. La touche **Suppr** fait de même quand la souris est sur la liste. |
| **Tout vider** | Retire toutes les images. |
| **▲ / ▼** | Monte ou descend les images sélectionnées dans la liste. Seuls les modes de paires *séquentiel* et *grille* tiennent compte de l'ordre. |
| **Référence** | L'image autour de laquelle les autres sont placées ; elle reste non déformée. **auto (centre)** prend l'image au milieu du groupe, ce qui donne en général le résultat le plus homogène. |
| **RAW via** | Le convertisseur RAW à utiliser ; voir [Fichiers RAW](#11-fichiers-raw). S'applique aux images ajoutées ensuite. |
| **RAW en demi-taille** | Décode les RAW et les FITS de caméras couleur en demi-résolution : environ 4× plus rapide et ¼ de la mémoire. S'applique aux images ajoutées ensuite. Les RAW sont relus en taille réelle quand vous enregistrez avec une **Taille de sortie** supérieure à 50 %. |
| **Ignorer l'orientation EXIF** | Charge les photos telles que le capteur les a enregistrées, sans les redresser d'après leur balise d'orientation : pour les photos aux balises fausses ou mélangées (p. ex. prises droit vers le haut ou le bas). S'applique aux images ajoutées ensuite ; un projet garde ce choix. |

La liste marque chaque entrée :

| Marque | Signification |
|---|---|
| ligne bleue | sélectionnée ; la plus foncée est l'image courante (pour l'affichage, la luminosité et le déplacement) |
| `R` | image de référence |
| `4345kp` | nombre de points clés trouvés |
| `NON RELIÉE` | l'image n'a pas pu être reliée au panorama (voir [4.3](#43-étape-2--appariement)) |

Les résultats d'appariement sont conservés quand vous réordonnez des images ou
en retirez d'autres, il n'est donc pas nécessaire d'apparier à nouveau.

**Pré-retouche des photos** (une section sous la liste des images) corrige les
photos avant l'assemblage, comme le ferait un dérawtiseur : les vues très sombres
ou inégales s'apparient et se fondent mieux une fois éclaircies et nettoyées
(comme avec Sequator, où retoucher d'abord les vues dans Lightroom aidait
souvent). Les corrections s'appliquent à toutes les photos, ou à des groupes de
photos avec leurs propres réglages.

| Commande | Effet |
|---|---|
| **Modifier** | Les photos que règlent les commandes ci-dessous : **Toutes les photos** (dès qu'il y a des groupes, **Autres photos** : celles qui ne sont dans aucun groupe) ou un groupe. **Sélectionner ses photos** les sélectionne dans la liste. |
| **✚ Groupe depuis la sélection** | Un nouveau groupe des photos sélectionnées dans la liste. Une photo est dans un groupe au plus. |
| **Groupes par rangées** | Un groupe par rangée du panorama, depuis le haut, trouvé d'après la direction des photos appariées (appariez d'abord). Les rangées près de l'horizon peuvent ainsi recevoir une autre exposition ou balance des blancs que la rangée au zénith. |
| **Supprimer le groupe** | Ses photos retournent avec les autres. |
| **Exposition (EV)** | Plus clair ou plus sombre, en IL (sur la lumière linéaire). |
| **Température**, **Teinte** | Balance des blancs, comme en Post-traitement (en kelvins avec la case **K**). |
| **Retirer les pixels chauds** | (Mode nuit) Retire les pixels chauds du capteur : les pixels qui ressortent au même endroit dans au moins la moitié des photos. Les étoiles se déplacent entre les photos d'un panorama, elles ne sont donc pas prises pour des pixels chauds. Pour toutes les photos ; il faut au moins trois photos de même taille et orientation. |
| **Appliquer à N photo(s)** | Pré-retouche les photos dont la pré-retouche a changé. Un changement de la seule exposition ou balance des blancs se fait sur les photos en mémoire (rapide) ; activer ou désactiver les pixels chauds relit les photos. Les points et les appariements restent. |

Tant que la section est ouverte, la photo sélectionnée montre la pré-retouche
avant de l'appliquer (à la taille de l'écran). Les photos ajoutées plus tard, un
projet ouvert et les fichiers RAW relus en pleine taille pour l'enregistrement
reçoivent aussi leurs pré-retouches ; un projet garde les groupes. Là où une
pré-retouche change l'exposition ou la balance des blancs d'une photo, sa
correction de luminosité repart de zéro : recliquez sur **◌ Vignetage** si vous
l'avez utilisé.

**Traces de satellites et d'avions** (mode nuit, une section sous Pré-retouche
des photos) recouvre les traces de satellites, d'avions et de météores avec le
ciel voisin, en gardant le bruit et sans les étoiles. Là où une autre photo
montre le même endroit, le panorama le prend de celle-ci, avec les vraies
étoiles.

| Commande | Effet |
|---|---|
| **Trouver les traces** | Cherche dans chaque photo des lignes droites plus claires que le ciel (quelques dixièmes de seconde par photo). Chaque court morceau d'une ligne est comparé au ciel à côté, si bien que les étoiles, les cimes des arbres et la Voie lactée ne sont pas prises pour des traces ; un trait court doit en plus être uniformément brillant sur sa longueur, contrairement à deux ou trois étoiles alignées. Le paysage, les arbres et l'horizon sont laissés de côté. Les traces très faibles peuvent être manquées : dessinez-les. Les traces trouvées sont activées. |
| La liste | Chaque trace : sa photo et sa longueur. La case l'active ou la désactive ; un clic sur le nom affiche la photo ; **✖** la supprime. **Tout activer**, **Tout désactiver** pour toutes. **Voir corrigé** montre la photo choisie sans les marques, les traces activées repeintes : la photo telle qu'elle entre dans le panorama. |
| **✎ Tracer une trace** | Pour une trace que la recherche a manquée : faites glisser le long de celle-ci sur la photo sélectionnée dans la vue Image. **Largeur (px)** règle la largeur de la bande recouverte. |

La vue Image montre les traces de la photo tant que la section est ouverte
(vert : activée ; désactivée : un trait fin de chaque côté, la trace elle-même reste dégagée) sur la photo telle que lue, si bien qu'une trace activée se voit sous sa marque translucide : ce qui sera repeint. **Voir corrigé** montre le résultat. Un projet garde les traces ;
l'enregistrement en pleine taille les recouvre aussi dans les photos en pleine
taille.

### 4.2 Étape 1 : points clés

Les points clés sont des endroits caractéristiques, comme des coins, des bords
et des étoiles, reconnaissables dans deux images qui se chevauchent.

Les curseurs sont sous **Avancé** (rarement utiles : les préréglages les règlent).

| Curseur | Par défaut | Signification |
|---|---|---|
| **Taille de détection (px)** | 2000 | L'image est réduite à cette taille (plus grand côté) avant la recherche. Plus grand est plus précis mais plus lent. |
| **Points clés max.** | 5000 | Limite par image. Les points sont répartis sur toute l'image. |
| **Seuil des coins** | 0.001 | Force minimale d'un coin. Plus bas trouve des coins plus faibles (utile pour le ciel ou le brouillard) ; plus haut ne garde que les forts. |
| **Débruitage (σ px)** | 1.5 | Floute le bruit du capteur avant la recherche. Montez-le (2–3) pour les **photos de nuit** ou à ISO élevé bruitées ; baissez-le (0,5–1) pour les champs d'étoiles et les photos de jour propres et détaillées. |

Cliquez sur **Détecter les points clés**. La vue montre l'image courante avec
les points en **cercles jaunes**. Ils doivent être répartis sur les parties de
l'image qui chevauchent d'autres images. Seules les images dont les réglages
ont changé sont retraitées. Les images sombres et linéaires (photos de nuit,
FITS) sont prises en charge : la détection ajuste le contraste en interne.

### 4.3 Étape 2 : appariement

L'appariement retrouve les mêmes points clés dans deux images. Ensuite,
**RANSAC** ne garde que les correspondances cohérentes avec un seul modèle
géométrique (les *inliers*).

**Quelles paires sont essayées (menu Paires) :**

| Paires | À utiliser quand |
|---|---|
| **toutes les paires** | Par défaut. Chaque image est essayée avec toutes les autres, donc **l'ordre n'a pas d'importance** et plusieurs rangées fonctionnent seules. Plus long avec beaucoup d'images (74 photos ≈ 35 s). |
| **séquentiel** | Une rangée, images dans l'ordre de prise de vue. Chaque image n'est appariée qu'avec la suivante. Le plus rapide. |
| **grille** | Plusieurs rangées dans un ordre connu : **Colonnes de la grille** images par rangée, rangée après rangée. Les voisines à droite, en dessous et en diagonale sont essayées. Activez **serpentin** si une rangée sur deux a été prise en sens inverse. |

**Réglages :**

| Commande | Par défaut | Signification |
|---|---|---|
| **Colonnes de la grille** | 5 | Images par rangée (mode grille seulement). |
| **Test du ratio** | 0.8 | De combien la meilleure correspondance doit dépasser la deuxième. Plus bas est plus strict (moins de correspondances, plus fiables) ; plus haut en donne davantage. |
| **Distance max.** | 0.35 | À quel point deux points clés peuvent différer tout en correspondant. |
| **Tol. RANSAC (px)** | 5.0 | À quelle distance (en pixels) une correspondance peut être du modèle tout en comptant comme inlier. |
| **Inliers min.** | 20 | Nombre minimal d'inliers pour qu'une paire compte comme un vrai recouvrement. |
| **Modèle** | homographie | Comment une image se projette sur une autre, voir plus bas. |
| **affiner** | activé | Affinage global, voir plus bas. |
| **plate solving des photos du ciel** | activé | Retrouve les photos du ciel dans un catalogue d'étoiles, voir plus bas. |
| **Distorsion de l'objectif** | Barillet / coussinet (k1) | Ce que l'affinage ajuste de la distorsion de l'objectif, voir plus bas. |
| **chaque image sa propre distorsion** | désactivé | Chaque photo a sa propre distorsion d'objectif, voir plus bas. |

**Quand une paire compte comme un vrai recouvrement :** il lui faut au moins
*Inliers min.* inliers, une nette majorité de ses correspondances doit
concorder et la transformation doit être plausible (elle ne doit pas replier
ni étirer exagérément l'image). Cela élimine les fausses correspondances entre
images qui ne se chevauchent pas.

**Modèles :**

| Modèle | À utiliser quand |
|---|---|
| **homographie** | Panoramas normaux : appareil tourné sur place. Par défaut. |
| **affine** | Scans, ou photos d'un objet plat pris de loin. |
| **similitude** | Seulement décalage, rotation et mise à l'échelle uniforme, p. ex. mosaïques au télescope avec rotation de champ. Stable avec peu de correspondances. |
| **translation** | Seulement décalage, p. ex. un scanner ou une platine de microscope. Le plus robuste, le moins souple. |

**Placement et affinage global (affiner) :** les images sont reliées par leurs
paires les plus fortes, à partir de l'image de référence. Avec **affiner**
activé (modèle homographie seulement), toutes les paires sont ensuite résolues
ensemble comme un seul appareil qui tourne. Les petites erreurs se répartissent
au lieu de s'additionner, et les boucles entre rangées se referment ; cela
supprime la plupart des fantômes. L'affinage estime aussi la distorsion en
barillet de l'objectif (forte sur les grands-angles) et la corrige au rendu.
Les paires qui ne cadrent pas avec la solution commune sont **rejetées
automatiquement**, car ce sont en général de fausses correspondances ou
quelque chose qui a bougé. La ligne d'état indique combien ont été rejetées et
l'**erreur typique par paire** (1–3 px, c'est bien).

**Distorsion de l'objectif.** **Distorsion de l'objectif** fixe ce que
l'affinage ajuste en plus des rotations : **Désactivé (rotations seules)** pour
les objectifs sans distorsion (ou des photos déjà corrigées) ; **Barillet /
coussinet (k1)**, par défaut, pour la simple courbure des lignes droites ;
**Polynomiale, en moustache (k1, k2)** pour la distorsion ondulée de nombreux
grands-angles, où les lignes se courbent dans un sens au centre et dans
l'autre dans les coins (k1·r² + k2·r⁴, comme dans Hugin et PTGui). Avec
**chaque image sa propre distorsion**, chaque photo a ses propres valeurs,
gardées proches des valeurs communes là où ses points en disent peu : pour un
zoom qui a glissé entre les prises, ou des photos de deux objectifs. La
rotation de chaque photo est toujours affinée séparément. La ligne d'état
indique les valeurs trouvées. Si l'erreur typique par paire baisse nettement,
le modèle plus riche en vaut la peine ; sinon, gardez le plus simple.

**Ciels de nuit : appariement par les étoiles.** Les points de coin apparient
rarement des images qui ne montrent que du ciel : chaque étoile ressemble à
toutes les autres. Quand les points d'une paire échouent, ce sont donc ses
**étoiles** qui sont comparées : des triangles d'étoiles voisines, par les
angles entre elles. Ces angles ne changent ni quand l'appareil tourne ni quand
le ciel tourne, si bien que des images prises à quelques minutes d'écart
s'apparient quand même. Ces paires portent *(étoiles)* dans le menu **Paire**
et la ligne d'état les compte. Seules les paires ayant assez d'étoiles dans le
recouvrement, dont une bonne part correspond, sont acceptées. Quelques dizaines
d'étoiles suffisent, même entre les nuages. Quand les
appareils visent très loin l'un de l'autre (une rangée vers le haut, une vers
le bas), les coins éloignés d'une photo sont derrière l'autre appareil ; seule
la partie couverte par les correspondances est alors jugée.

**Ciels nocturnes : plate solving.** Les photos qui ne montrent (presque) que
du ciel (95 % ou plus, tel que le programme le mesure) sont retrouvées dans un
catalogue d'étoiles fourni avec le programme (Hipparcos et Tycho-2, environ
42 000 étoiles jusqu'à la magnitude 8) : leurs étoiles sont identifiées, sans
aucune indication de la direction de l'appareil. Deux telles photos qui se
chevauchent sont alors reliées par les étoiles identifiées dans les deux, même
si le recouvrement est petit ou si l'appariement a échoué, et une paire mal
appariée est corrigée. Le catalogue mesure aussi exactement la focale de chaque
photo, de sorte qu'un zoom qui a glissé entre des prises de même focale EXIF
est lui aussi pris en compte. La liste des images marque les photos trouvées
d'un ★ ; la vue de l'image donne le centre (ascension droite, déclinaison), le
nombre d'étoiles identifiées et le champ, et entoure ces étoiles en bleu. Les
photos avec du paysage restent à l'autre appariement. Moins d'une seconde par
photo ; **plate solving des photos du ciel** le désactive.

**Grille du ciel.** Avec des photos retrouvées dans le catalogue d'étoiles,
**Montrer ▾ → ⊕ Grille du ciel** au-dessus de la vue trace les coordonnées du ciel sur le
panorama, comme la grille céleste de Siril : lignes d'ascension droite et de
déclinaison avec leurs valeurs, et cercles avec les noms des étoiles les plus
brillantes, des objets de Messier et d'autres objets du ciel profond brillants
(davantage en zoomant ; seulement là où une photo montre le ciel). Elle repose
sur toutes les étoiles identifiées sur les photos et suit donc la projection,
le tangage et le roulis du panorama ; là où le ciel a tourné entre les prises,
elle est approximative (le coin de la vue indique sa précision). Elle n'est
dessinée que dans la vue, pas enregistrée.

Le **▾** à côté choisit ce que la grille montre : la **Grille AD / Déc**, une
**Grille hauteur / azimut** (des cercles tous les 10° depuis l'horizon, les
directions N, NE, E … et les lignes d'azimut jusqu'à 5° sous l'horizon ;
redressez d'abord l'horizon, les hauteurs sont comptées depuis lui), les
**Lignes des constellations** entre leurs étoiles principales, les **Noms des
constellations**, les **Limites des constellations** (constellations
occidentales, de KStars) et les **Noms des étoiles et des objets** ;
avec **Noms de catalogue**, α Persei, M31 et NGC 869 remplacent Mirfak, la
galaxie d'Andromède et l'amas h Persei. La grille
n'est pas dessinée sur le premier plan (arbres, collines, bâtiments) ;
**Aussi sur le premier plan** la dessine partout. Les couleurs de la grille, de
la grille hauteur / azimut et des constellations se règlent dans
**Apparence ▾ → Couleurs des repères**.

**Coordonnées célestes dans le FITS.** Un panorama enregistré en FITS (avec
des photos trouvées dans le catalogue d'étoiles) porte aussi les coordonnées
célestes de chaque pixel, au standard FITS (WCS), dans sa projection. Siril,
PixInsight, astropy ou DS9 affichent alors l'ascension droite et la
déclinaison et peuvent l'annoter. La précision est celle de la grille du ciel
(un dixième de degré environ) ; le message d'enregistrement indique *avec
coordonnées célestes (WCS)*. Les fichiers XISF les ont aussi (en mots-clés
FITS). De même un empilement enregistré en FITS ou XISF dans Empilement
d'étoiles : l'image finie est résolue sur son ciel (pas les filés d'étoiles), et
le journal dit si cela a réussi.

**Un zoom qui a glissé.** Tourné vers le haut ou le bas, une bague de zoom peut
tourner sous son propre poids entre les prises. Avec des fichiers RAW, la
focale de chaque photo est connue : les points sont cherchés à la même échelle
dans toutes, et l'affinage ajuste chaque focale séparément. La ligne d'état
indique alors *Le zoom a changé entre les prises (15–17 mm)*.

**Le ciel qui tourne.** Le ciel tourne de 15° par heure : des rangées prises à
dix minutes d'écart le voient décalé de 2,5°. Quand les
photos contiennent leur heure de prise (les fichiers RAW, mais aussi les JPEG,
TIFF ou PNG qui ont gardé les données de l'appareil), l'affinage mesure cette rotation à
partir des paires d'étoiles et des paires au sol ensemble, et les appareils
sont bien placés. La ligne d'état indique *le ciel a tourné de 14,9°/heure
entre les prises* : proche de 15, c'est réussi. Au rendu, les étoiles de toutes
les photos apparaissent comme à un même instant (le milieu de la séance), tandis
que le sol et la lueur du ciel restent à leur place ; près des arbres et autres
silhouettes, chaque photo reste telle que prise.

**Boutons :**

- **Apparier** : apparie les paires choisies dans le menu Paires (en
  parallèle), puis place et affine.
- **Réapparier la paire** : apparie seulement la paire affichée, avec les
  réglages actuels.
- **Écarter la paire** : n'utilise plus la paire affichée (pour une
  correspondance visiblement fausse) ; le placement est refait sans elle.
- **Exécuter toutes les étapes** : points clés, appariement, placement et
  aperçu d'un coup.

La vue **Correspondances de la paire** montre deux images côte à côte :

- **lignes vertes** : inliers (correspondances correctes)
- **lignes rouges** : aberrants. Masquez-les avec l'interrupteur **aberrants**.

Le menu **Paire** liste les paires acceptées avec leur nombre d'inliers. Les
paires marquées *rejetée* ont échoué à un contrôle ; le texte sous le menu dit
pourquoi.

**À quoi ressemble un bon résultat :** des dizaines de lignes vertes ou plus,
décrivant toutes le même décalage, et une erreur moyenne de 1–2 px.

**Images non reliées :** une image sans paire acceptée avec les autres est
marquée `NON RELIÉE` dans la liste et **laissée hors du panorama**, pour ne pas
le gâcher. Activez **montrer les images non reliées** (au-dessus de l'image, seulement s'il y a de telles images) pour
afficher ces images sur une rangée sous le panorama et les placer à la main
avec **Ctrl+glisser**.

**Points de contrôle à la main.** Quand deux images ne s'associent pas
seules (un ciel peu contrasté, l'herbe sous le trépied, une paire mal associée),
placez vous-même des points correspondants, comme dans PTGui : **✚ Points de
contrôle…** dans le panneau d'association ouvre côte à côte les deux images de la
paire affichée, chacune avec son propre zoom. Choisissez d'autres images avec
**Gauche** / **Droite**, ou parcourez les paires une à une avec **◀ Paire** et
**Paire ▶**. Cliquez un point dans une image, puis le même point dans
l'autre ; **aimanter aux étoiles** place le clic au centre de l'étoile la plus
proche. Deux points suffisent pour le modèle habituel (homographie) ; placez-en
4 à 8 répartis sur le recouvrement. Dès qu'il y en a assez, une ligne à chaque
point montre où le calcul le place (ligne longue : point erroné ; un clic droit
le supprime), et une croix jaune indique où devrait se trouver le partenaire
d'un nouveau point. Cochez **les points sont des étoiles** pour des points dans
le ciel entre des prises espacées de quelques minutes. **✔ Utiliser les points**
crée la paire : elle remplace tout autre résultat pour ces deux images, est
gardée lors d'une nouvelle association (**Réapparier la paire** la remplace), n'est jamais
rejetée par l'affinage et est enregistrée dans le projet.

Vous pouvez aussi cliquer d'abord plusieurs points dans une image, puis les mêmes
points dans l'autre, dans le même ordre : ceux qui attendent leur pendant sont
jaunes et numérotés. Les points pas encore utilisés sont gardés quand vous fermez
l'éditeur ou montrez une autre paire (jusqu'à la fermeture du programme) :
rouvrez les deux mêmes images, ils y sont.

**Vos points décident.** Là où les points que vous avez placés contredisent les
paires trouvées automatiquement, les photos suivent vos points ; les paires
automatiques qui sont alors très décalées sont rejetées par l'affinage (avec
**affiner** activé). La ligne d'état indique la précision de vos points. Si une
photo est au mauvais endroit et y reste, ou si sa voisine bouge à sa place,
placez des points entre cette photo et **deux** de ses voisines : une seule paire
ne peut pas dire laquelle de ses deux photos est mal placée. Si vos points ne
concordent pas alors que chacun marque la même chose sur les deux photos,
utilisez **Écarter la paire** sur une mauvaise paire de ces photos.

### 4.4 Étape 3 : projection

Voir [Projections](#6-projections) pour l'aspect de chacune.

| Commande | Signification |
|---|---|
| **Menu de projection** | 14 projections, voir [Projections](#6-projections) |
| **Focale (× auto)** | La focale est estimée à partir des correspondances. Ce curseur la met à l'échelle. Si le panorama semble comprimé ou étiré en largeur, essayez des valeurs entre 0,8 et 1,2. |
| **Lacet (°)** | Tourne tout le panorama vers la gauche ou la droite : choisit quelle direction est au centre. Utile pour les panoramas à 360° (p. ex. pour mettre le cœur de la Voie lactée au milieu plutôt qu'au bord). Le programme le règle de lui-même quand un panorama qui ne fait pas le tour complet aurait une extrémité coupée et affichée à l'autre bord ; une valeur que vous avez choisie est conservée. |
| **Tangage (°)** | Incline tout le panorama vers le haut ou le bas. Servez-vous-en pour **redresser un horizon courbé** (par exemple si l'appareil visait vers le bas). |
| **Roulis (°)** | Fait pivoter tout le panorama. Servez-vous-en pour mettre de niveau un horizon penché. |
| *Réglage fin* | Lacet, tangage et roulis ont chacun un curseur, un champ numérique et **◀ ▶**. Les curseurs de tangage et de roulis sont fins près de 0° (là où sont en général les corrections) et grossiers plus loin. Faites glisser lentement le champ numérique pour 0,02° par pixel, ou cliquez et tapez ; un double-clic met 0°. **◀ ▶** avancent de 0,1° (avec Maj, de 1°). |
| **⟷ Horizon auto** | Trouve l'horizon dans l'aperçu et règle le tangage et le roulis pour qu'il soit droit (le lacet reste). Voir plus bas. |
| **✎ Horizon à la main** | Cliquez vous-même des points le long de l'horizon, puis **✔ Redresser l'horizon**. Voir plus bas. |
| **⊙ Centrer un point** | Cliquez un point du panorama : le lacet et le tangage l'amènent au centre de la vue ; le roulis reste. Voir plus bas. |
| **Réinitialiser focale / lacet / tangage / roulis** | Remet ces quatre curseurs à leurs valeurs par défaut. |

Le titre de la vue indique la taille du panorama, la focale en pixels, le
champ de l'image de référence et l'erreur d'alignement typique.

Ces commandes mettent l'aperçu à jour aussitôt (dès qu'un aperçu existe).

**Redresser l'horizon automatiquement.** Un panorama sort rarement avec un
horizon droit : si la photo de référence visait un peu vers le haut ou le bas,
l'horizon se courbe en vague ou en U, et un trépied pas de niveau l'incline.
**⟷ Horizon auto** trouve le bord du ciel dans l'aperçu (où le ciel rencontre
le sol, colonne par colonne), le lisse par une courbe du 4e ordre (arbres
isolés, collines et lampadaires comptent moins) et tourne la vue (**tangage**
et **roulis** ; le **lacet** reste) jusqu'à ce que tous ses points soient à la
même hauteur. Sur la sphère c'est exact : un horizon de niveau est une droite
à travers un panorama cylindrique, sphérique, Mercator, Hammer ou Mollweide ;
en rectiligne il est placé sur la ligne du milieu, le seul endroit où il y est
droit. L'horizon trouvé est tracé en vert (avec les **superpositions**), on le
voit devenir droit ; la ligne d'état dit de combien il était décalé. Annuler
(Ctrl+Z) rend les anciens angles. Le bord du ciel est la silhouette, pas
toujours le vrai horizon : dans un panorama de moins de 90° une pente du
terrain ressemblerait à une inclinaison, un roulis de plus de 8° n'y est donc
pas appliqué. Dans un panorama de plus de 200°, l'horizon est un cercle autour de
l'appareil : le programme y prend le cercle sur lequel se trouvent les passages du
clair au sombre du plus grand nombre de colonnes ; l'herbe claire ou un chemin
sous la silhouette ne le trompent donc pas.

**Marquer l'horizon à la main.** Là où la silhouette n'est pas l'horizon
(collines, ville, brouillard), **✎ Horizon à la main** permet de le marquer :
cliquez 2 points ou plus le long de l'horizon sur le panorama, répartis sur sa
longueur (clic droit retire le plus proche). Une courbe passe par eux (du 4e
ordre ; par 4 points, du 3e) ; **✔ Redresser l'horizon** (ou Entrée) le
redresse comme ci-dessus, Échap annule.

**Deux points suffisent** pour un horizon droit mais incliné : la droite qui les relie règle le roulis ; 4 ou plus suivent un horizon qui se courbe. **⊙ Centrer un point** : cliquez un point du panorama (sur l'horizon, un sommet, un bâtiment) et le lacet et le tangage tournent la vue pour qu'il vienne au centre, à la hauteur de l'horizon dans une vue cylindrique ou sphérique. **▦ Grille** au-dessus de la vue y superpose une grille de lignes droites (affichage seulement), pour juger si l'horizon et les verticales sont devenus droits.

Les deux ne sont proposés que là où un horizon de niveau peut être droit :
rectiligne, cylindrique, sphérique, Mercator, Hammer et Mollweide, pas pour
petite planète, tunnel, fisheye, stéréographique ni les projections
transverses.

### 4.5 Étape 4 : composition

| Commande | Signification |
|---|---|
| **Fusion** | *Avancé.* **intelligent** (par défaut) : fusion multibande avec suppression des fantômes. Le détail fin vient d'une seule image à chaque endroit, il n'y a donc pas d'images doubles de personnes, de lumières ou d'objets proches. Les différences de luminosité sont fondues sur une large zone, il n'y a donc pas de raccords durs. Là où les images qui se chevauchent ne concordent pas (quelque chose a bougé), toute la zone vient d'une seule image. **fondu** : mélange doux simple ; montre des fantômes là où quelque chose a bougé. **couture** : chaque pixel vient de l'image la plus centrale ; pas de fantômes, mais des raccords durs. **moyenne** : simple moyenne ; surtout pour vérifier l'alignement. |
| **Taille de l'aperçu (px)** | *Avancé.* Taille de l'aperçu (plus grand côté). Plus grand est plus net mais plus lent. Zoomer calcule de toute façon le détail (voir [Se déplacer dans la vue](#5-se-déplacer-dans-la-vue)). |
| **Exposition (EV)** | Éclaircit ou assombrit tout le panorama, de −3 à +8 EV (+1 EV = deux fois plus lumineux). Les panoramas astro sombres demandent souvent +1,5 à +4. |
| **Luminosité (sél.)** | *Avancé → Corriger une photo.* Facteur de luminosité des images **sélectionnées**. |
| **montrer les images non reliées** | Au-dessus de l'image, seulement si des images ne sont pas reliées. Les montre sur une rangée sous le panorama, pour les placer à la main ; tant qu'elles sont montrées, elles sont aussi dans le fichier enregistré. |
| **Exposition automatique** | Règle l'**Exposition** d'après l'aperçu actuel : la luminosité typique en gris moyen, sans écrêter plus que les 0,5 % les plus brillants (étoiles, lampes). |
| **Égaliser** | Rend les photos aussi lumineuses et de même couleur là où elles se recouvrent : facteurs de luminosité et de couleur par photo, mesurés sur tout le recouvrement, ciel uni compris (les zones brûlées et les nuages qui passent ne comptent pas). Les téléphones changent l'exposition et la balance des blancs d'une vue à l'autre, ce qui donne un ciel en taches. **après l'appariement** (coché au départ) le fait de lui-même après chaque appariement, sauf pour les photos du ciel nocturne, où **◌ Vignetage** le fait mieux. **↺ Telles que prises** retire les facteurs. |
| **◌ Vignetage** | Mesure les coins plus sombres des photos (vignetage) dans les recouvrements, avec la luminosité de chaque photo, et retire les deux : pas de bandes dans un ciel bleu ou nocturne dégagé là où les photos se rejoignent. Une seule courbe pour toutes les photos (un objectif). Cliquer à nouveau le désactive ; il est enregistré dans le projet. **Vignetage : coins plus sombres (EV)** (Avancé) en dessous règle la quantité à la main, même sans mesure (une chute simple alors) ; **Vignetage ±** dans *Corriger l'image choisie* change la part d'une photo (−1 aucune, +1 double). **Dégradés par photo** (activé) mesure aussi le dégradé propre à chaque photo, un côté plus clair que l'autre, et le retire : pour les raccords où le ciel s'est éclairci d'un côté pendant la prise du panorama (une ville, l'aube, la lune), un reflet, ou un objectif plus sombre d'un côté. Seul ce qui fait que les photos ne concordent pas est retiré ; le dégradé propre au ciel reste (pour l'extraction du fond ensuite). La ligne d'état indique le plus fort dégradé trouvé. |
| **Réinitialiser les décalages** | Annule tous les déplacements manuels. |
| **Recadrage automatique** | Coupe le panorama au plus grand rectangle entièrement couvert d'images, les bords noirs et irréguliers disparaissent. L'aperçu montre alors le résultat recadré, et **⬇ Enregistrer le panorama…** l'enregistre. La ligne d'état indique quelle part est gardée. Redressez d'abord l'horizon (tangage, roulis) ; un panorama courbé ne laisse qu'un rectangle étroit. |
| **Annuler le recadrage** | Retire le recadrage. Il est aussi retiré automatiquement quand vous changez quoi que ce soit qui déplace les images (projection, focale, lacet, tangage, roulis, déplacements, appariement). |
| **✂ Recadrer** (au-dessus de la vue) | Délimitez la partie du panorama à garder : tracez un cadre, ajustez-le par ses bords ou ses coins, faites-le glisser de l'intérieur pour le déplacer, puis **✂ Recadrage : terminé** (Échap annule). Seule cette partie est calculée et enregistrée : un grand panorama demande moins de mémoire, et l'onglet Post-traitement n'est pas nécessaire pour un simple recadrage. Il s'annule comme le recadrage automatique et disparaît quand la géométrie change. |
| **⬇ Enregistrer et post-traiter…** (cadre en bas à droite) | Enregistre le panorama, puis l'ouvre dans l'onglet Post-traitement. |
| **◧ Remplir les zones vides** (étape 4) | Remplit les coins et bords vides d'un ciel et d'un sol inventés (remplissage automatique), voir plus bas. |
| **Décaler la sélection ← ↑ ↓ →** | *Avancé → Corriger une photo.* Déplace l'image courante d'un pixel d'aperçu (voir plus bas). |
| **Corriger l'image choisie** | *Avancé → Corriger une photo.* Tourne à la main l'image choisie autour de son propre centre et ajoute à sa distorsion d'objectif (k1, k2), voir plus bas. |

Dans la vue **Panorama**, le contour de chaque image est dessiné et numéroté :

- **trait orange épais** : l'image courante
- **tirets bleu clair** : les autres images sélectionnées
- **zigzag cyan** : l'image de référence
- **trait blanc fin** : les autres images
- **lignes jaunes** de centre à centre : les liens utilisés pour placer les images

Désactivez-les avec **superpositions** dans la barre d'outils pour voir le
panorama seul.

**Cliquez dans un contour** pour sélectionner cette image (fonctionne aussi
sans superpositions).

**Déplacer des images à la main :** maintenez **Ctrl** et faites glisser une
image, ou utilisez les flèches du clavier ou les boutons de décalage. L'image
bouge avec les images qui y sont rattachées plus loin de la référence (le long
des liens jaunes). L'image de référence ne bouge pas ; utilisez le tangage et
le roulis pour tout déplacer.

**Corriger une image.** **Corriger l'image choisie** (sous les boutons de
décalage) tourne l'image choisie autour de son propre centre (**Rotation
(°)**), pour une photo un peu tournée par rapport à ses voisines, et ajoute à
sa distorsion d'objectif : **Distorsion k1 +** courbe les lignes droites
(− barillet, + coussinet), **Distorsion k2 +** agit surtout dans les coins ; de
signe opposé à k1, il corrige la distorsion en moustache. Les valeurs trouvées
par l'affinage sont affichées en dessous. Les corrections s'appliquent à
toutes les images choisies ; **Distorsion pour toutes les images** donne à
chaque image les mêmes k1 et k2 (un seul objectif), **Réinitialiser** les
supprime. Elles peuvent être annulées, sont enregistrées dans le projet, et un
nouvel affinage les conserve.

**Masques d'image source.** Là où le fondu choisit la mauvaise photo (un arbre
ou une personne qui a bougé, une voiture, un fantôme), indiquez-lui laquelle
prendre : **✐ Masques d'image** au-dessus de la vue. Maj+clic sur le panorama
choisit l'image sous le curseur (nouveau Maj+clic : l'image suivante à cet
endroit ; son contour est tracé dans sa couleur), ou tapez son numéro. Peignez
ensuite au bouton gauche là où cette image doit être utilisée ; le bouton droit
efface. Chaque image a son propre masque : peignez autant d'images que
nécessaire (la ligne sous les boutons les énumère ; ✕ en supprime un). Les
masques sont affichés teintés et numérotés, l'aperçu se met à jour après chaque
trait, et le bord est doux, si bien que le changement est sans couture. Les
masques appartiennent à l'image (ils restent en place quand vous changez la
projection ou le recadrage), s'annulent et sont enregistrés dans le projet.

**Remplir les zones vides (remplissage automatique).** **◧ Remplir les zones
vides** à l'étape 4 remplit les parties du rectangle qu'aucune photo ne
couvre (coins et bords vides ; dans le cadre de recadrage s'il y en a un) d'un
contenu inventé qui prolonge les alentours, comme le fait Microsoft ICE : le
ciel continue avec sa luminosité et sa couleur, avec des étoiles et du grain
copiés des photos, le sol avec son herbe. Chaque petite partie de la zone vide
prend le morceau le plus semblable des photos, du grossier au fin, et en taille
réelle le détail photographié y est recopié. L'aperçu le montre et
l'enregistrement le fait en taille réelle (le message indique la part
inventée). Cela convient à un ciel un peu court en haut ou à un bord irrégulier
; une grande zone vide devient un ciel plausible mais inventé. C'est inventé :
vérifiez avant de publier, et dites-le là où cela compte (concours, science). Tant qu'il est activé, une ligne orange au-dessus de la vue le rappelle, et un fichier FITS ou XISF ne reçoit pas de coordonnées célestes (les étoiles inventées ne sont pas réelles).

### 4.6 Étape 5 : étirement

Cette étape est affichée en mode Nuit (aussi avec **Simple** activé).

Les images astronomiques (et les rendus RAW sombres) sont en général
**linéaires** : le détail intéressant se trouve dans les quelques pour cent
les plus sombres de la plage de luminosité et l'image paraît presque noire.
L'étirement de l'histogramme le rend visible.

| Commande | Signification |
|---|---|
| **Histogramme** | Répartition de la luminosité de l'aperçu du panorama (dans la vue Panorama) ou de l'image courante (dans les autres vues), en échelle logarithmique. La **ligne bleue** marque le point noir, la **ligne blanche** le point blanc, et la **courbe orange** montre comment la luminosité d'entrée (de gauche à droite) devient la luminosité de sortie (de bas en haut). |
| **Point noir** | Tout ce qui est à cette luminosité ou en dessous devient noir. Placez-le juste sous le fond du ciel (le bord gauche du pic principal de l'histogramme). |
| **Tons moyens** | Éclaircit (valeurs plus petites) ou assombrit (valeurs plus grandes) les tons moyens sans écrêter. 0,5 est neutre. Les images de ciel profond demandent en général 0,005–0,05. |
| **Point blanc** | Tout ce qui est à cette luminosité ou au-dessus devient blanc. |
| **Étirement automatique** | Règle les trois d'après l'histogramme actuel : point noir juste sous le fond du ciel, tons moyens pour que le fond arrive vers 25 % de gris (la même idée que l'étirement d'écran automatique de PixInsight). |
| **Réinitialiser l'étirement** | Retour à aucun étirement (0 / 0,5 / 1). |

- L'étirement ne change que la façon dont les images sont **affichées** et
  dont le panorama est enregistré en TIFF, PNG ou JPEG. L'appariement travaille
  toujours sur les données d'origine.
- **Les fichiers FITS** reçoivent un étirement automatique pour l'affichage au
  chargement, calculé sur toutes les images FITS chargées ensemble.
- Changer l'étirement est instantané : rien n'est à recalculer.
- L'**Exposition** est appliquée avant l'étirement.

**Vue : ce que vous voyez et ce qui est enregistré.** **Vue** au-dessus de
l'aperçu choisit comment le panorama est montré à l'écran. **Tel qu'enregistré** (par
défaut) montre ce qu'écrira **Enregistrer le panorama…** : l'image étirée ou, quand le fichier
recevra des données linéaires, ces données éclaircies pour l'écran seulement.
Les autres entrées sont les modes d'affichage de Siril : *Linéaire*,
*Logarithme*, *Racine carrée*, *Au carré*, *Asinh*, *AutoStretch* ou
*Égalisation d'histogramme*, avec **Low** et **High** : les valeurs sous Low
sont noires, au-dessus de High blanches (pour des données linéaires faibles,
essayez High vers 0,01–0,1 ; ↺ les remet). Ils ne changent que l'écran, jamais
le fichier, et la note orange **affichage seul** reste à côté ; les changements
d'étirement n'y apparaissent pas, jugez donc l'étirement dans **Tel qu'enregistré**. En mode
Nuit, une ligne sous la barre d'outils dit ce que contiendra le fichier. S'il
contiendra des données linéaires, **5 · Étirement** est grisé, car l'étirement ne serait
pas dans le fichier : choisissez **Étirée (pour la visualisation)** au-dessus de **Enregistrer le panorama…** pour
l'enregistrer étiré. Voir *Ce que vous voyez et ce qui est enregistré* au
chapitre 13. Le résultat de l'empilement d'étoiles et l'onglet
Post-traitement ont le même menu.

### 4.7 Annuler, rétablir et projets

**Annuler / rétablir :** **↶** et **↷** au-dessus de la vue, ou **Ctrl+Z** et **Ctrl+Y** (aussi **Ctrl+Maj+Z**). La ligne d'état
indique ce qui a été annulé, p. ex. *« Annulé : Tangage (°) 0 → 10 »*.

- Annulable : chaque curseur, menu et interrupteur des réglages ; l'ajout, le
  retrait et la réorganisation des images ; les résultats d'appariement
  (Apparier, Réapparier, Écarter) ; l'image de référence ; les déplacements
  manuels ; la luminosité ; le recadrage automatique.
- Faire glisser un curseur compte pour **une** étape, quelle que soit la durée.
  Des changements sur deux commandes différentes font toujours deux étapes.
- Les images retirées restent en mémoire pour l'annulation, elles reviennent
  donc aussitôt, avec leurs résultats d'appariement.
- Les 100 dernières étapes sont gardées. Non annulable : ce qui ne touche que
  l'affichage (zoom, vue affichée, superpositions), **RAW via** et **RAW en
  demi-taille**, et l'enregistrement de fichiers.

**Projets :** **⬇ Enregistrer le projet…** (en haut de la colonne de gauche)
écrit un fichier de projet avec l'extension **`.ppr`**. **⇪ Ouvrir un
projet…** le recharge. Vous pouvez aussi taper le chemin d'un fichier
`.ppr` dans le champ de chemin et appuyer sur Entrée, ou lancer le
programme avec : `panostitch mon_pano.ppr`. Les projets enregistrés par des versions
antérieures (`.panoproj`) s'ouvrent toujours et gardent leur nom à l'enregistrement.

Un projet contient :

- les images (chemin complet et chemin relatif au fichier de projet)
- tous les réglages : curseurs, menus, interrupteurs, y compris l'étirement
- les résultats d'appariement, rien n'est donc à apparier à nouveau
- les déplacements manuels, les facteurs de luminosité, l'image de référence
  et le recadrage
- **RAW via** et **RAW en demi-taille**, pour que les images soient chargées
  de la même façon

Il **ne** contient **pas** les images elles-mêmes ; elles sont chargées depuis
leurs fichiers. Si vous déplacez les photos avec le fichier de projet (p. ex.
tout le dossier), elles sont retrouvées par le chemin relatif. Les fichiers
manquants sont signalés et laissés de côté.

Les réglages sont dans le fichier sous forme de texte lisible (format TOML) ; les
points de correspondance sont compressés et prennent environ 15 ko par image. Les
projets enregistrés avant la version 0.6 s'ouvrent comme avant et deviennent plus
petits quand vous les enregistrez à nouveau. La version 0.5 ouvre un projet de la
0.6, mais associe de nouveau les images.

---

## 5. Se déplacer dans la vue

| Action | Souris | Clavier | Bouton |
|---|---|---|---|
| Déplacer | glisser avec le bouton **gauche** | flèches (vues Image et Paire) | |
| Zoomer | molette vers le haut | `+` | **Montrer ▾ +** |
| Dézoomer | molette vers le bas | `-` | **Montrer ▾ −** |
| Réinitialiser le zoom | | `F`, `0` ou `Début` | **Ajuster** |
| Sélectionner une image (vue Panorama) | clic dans son contour | | |
| Afficher / masquer contours, numéros, liens | | | interrupteur **superpositions** |
| Déplacer une image (vue Panorama) | **Ctrl + glisser** | flèches (`Maj` = 10 pas) | **← ↑ ↓ →** |
| Annuler | | `Ctrl+Z` | **↶** |
| Rétablir | | `Ctrl+Y` ou `Ctrl+Maj+Z` | **↷ Rétablir** |

Les boutons **Image + points clés**, **Correspondances de la paire** et
**Panorama** passent d'une vue à l'autre.

**Autres raccourcis** (survolez un bouton pour voir son raccourci) :

| Touches | Assemblage de panoramas | Empilement d'étoiles |
|---|---|---|
| `Ctrl+Entrée` | **▶ Exécuter toutes les étapes** | **▶ Démarrer** |
| `P` / `Ctrl+P` | `P` : **◐ Aperçu** | `Ctrl+P` : **◐ Aperçu rapide** |
| `Ctrl+S` | enregistrer le projet (directement dans le fichier ouvert ; la première fois, demande un nom) | idem |
| `Ctrl+Maj+S` | **⬇ Enregistrer le panorama…** | |
| `Ctrl+O` | **⇪ Ouvrir un projet…** | idem |
| `Échap` | | annuler l'empilement en cours |
| `F` | ajuster l'image à la vue | idem |
| `F1` | ce manuel, au chapitre de l'onglet | idem |

Sous macOS, utilisez `Cmd` au lieu de `Ctrl`.

**Fermer la fenêtre** demande d'abord si un empilement est en cours ou si le
travail d'un onglet n'est pas enregistré dans un fichier de projet. Vous
pouvez alors enregistrer le projet, quitter quand même ou annuler.

**Zoom net :** l'aperçu est une image réduite. Quand vous zoomez dans le
panorama et marquez une pause, la zone visible est recalculée à la résolution
de l'écran à partir des images d'origine, pour vérifier les détails fins et
les raccords.

---

## 6. Projections

Un panorama couvre plus qu'une photo plate ne peut montrer, le programme doit
donc *projeter* la vue sur une image plate. Chaque projection déforme quelque
chose :

| Projection | Aspect | Idéal pour | Limites |
|---|---|---|---|
| **rectilinéaire** | une photo ordinaire : les droites restent droites | panoramas étroits (jusqu'à ~100°), architecture, mosaïques au télescope | les bords s'étirent énormément quand la vue s'élargit |
| **cylindrique** | les droites horizontales se courbent, les verticales restent verticales | la plupart des panoramas horizontaux | pas pour les vues hautes (le haut et le bas s'étirent) |
| **sphérique** (équirectangulaire) | comme la cylindrique, avec moins d'étirement vertical | panoramas très larges ou à 360°, visionneuses de panoramas | les droites se courbent |
| **Mercator** | entre cylindrique et sphérique | panoramas larges avec un peu de hauteur | étire près du haut et du bas |
| **stéréographique** | façon fisheye, garde les formes rondes | champs très larges, images créatives | forte courbure |
| **cylindrique transverse** | la cylindrique couchée : les verticales se courbent, les horizontales restent droites | **panoramas verticaux** (de l'horizon au zénith), l'arche de la Voie lactée debout | pas pour les larges balayages horizontaux (ils s'enroulent par le haut et le bas) |
| **Mercator transverse** | comme la cylindrique transverse, moins étirée sur les côtés | panoramas verticaux avec un peu de largeur | comme ci-dessus |
| **fisheye** (équidistant) | image ronde, distance au centre proportionnelle à l'angle | **vues du ciel entier** : inclinez avec le tangage pour mettre le zénith au centre | bords comprimés |
| **fisheye équisolide** | image ronde qui garde les surfaces en proportion | vues du ciel entier, comme rendent la plupart des fisheyes | bords encore plus comprimés |
| **petite planète** | le sol au centre, le ciel autour en anneau | panoramas à 360° avec le sol, créatif | demande un panorama qui descend très bas |
| **tunnel** | le ciel au centre, l'horizon autour | ciels nocturnes à 360°, filés d'étoiles, arbres vus d'en bas | demande un panorama qui monte très haut |
| **orthographique** | un globe vu de l'extérieur | créatif ; montre une moitié de la sphère | bords très comprimés |
| **Hammer** (Hammer–Aitoff) | une carte ovale de toute la sphère aux surfaces relatives justes | panoramas de sphère complète en une image, cartes du ciel entier | formes déformées près des bords |
| **Mollweide** | une carte ovale équivalente, plus plate aux pôles | comme Hammer ; la carte classique du ciel entier en astronomie | formes déformées près des bords |

Si l'horizon fait un sourire ou une moue, ajustez **Tangage (°)**. S'il penche,
ajustez **Roulis (°)**. **Lacet (°)** tourne la vue sur le côté. Pour les vues
fisheye, petite planète et tunnel, le tangage décide de ce qui est au centre.

---

## 7. Conseils pour de bons panoramas

- **Faites chevaucher** les prises voisines de 30–50 %, aussi entre les
  rangées. Pour les mosaïques au télescope, 15–25 % suffit en général.
- **Tournez l'appareil** autour de l'objectif, pas autour de vous. Utilisez un
  trépied si possible, idéalement avec une tête panoramique.
- **Verrouillez l'exposition, la balance des blancs et la mise au point** (mode
  manuel), pour que toutes les images concordent.
- **Scotchez la bague de zoom** pour les panoramas de nuit : tourné vers le
  haut, un zoom peut glisser. PanoStitch s'en accommode, mais une focale fixe
  s'apparie le mieux.
- Évitez les objets en mouvement dans les zones de recouvrement, ou prenez-les
  sur une seule image.
- **Gardez l'appareil de niveau.** Un appareil penché courbe l'horizon (se
  corrige avec le tangage et le roulis).
- Pour les longues séries, vérifiez d'abord le résultat avec **RAW en
  demi-taille** activé.
- N'enregistrez pas le résultat dans le dossier des images sources si vous
  chargez les images par dossier. Les fichiers nommés `panorama…` sont ignorés,
  les autres noms non.

---

## 8. Empilement d'étoiles

L'onglet **Empilement d'étoiles (paysage / filés)** (en mode Nuit) combine de
nombreuses poses de la même scène en une seule image : un ciel peu bruité aux
étoiles nettes, ou des filés d'étoiles. Il est fait pour l'astrophotographie de
paysage : l'appareil est sur un trépied, le ciel bouge d'une image à l'autre,
le premier plan non.

Il fonctionne comme Sequator, avec ce qui manque à Sequator : offsets et darks
de flat, sortie linéaire 32 bits, une image de premier plan séparée, des filés
d'étoiles sans trous, la détection automatique du ciel et pas de boîte noire :
chaque image est mesurée et notée, un graphique montre les mesures et un
journal liste chaque étape avec ce qu'elle a fait et sa durée.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Photos               │ [Image de référence]              │ Après l'empilement      │
│  Brutes              │ [Résultat] [Rapport]              │  Fond, Couleurs         │
│  Image de référence  │                                   │  Bruit de couleur       │
│  ▸ Darks, flats …    │   image de référence (tracez-y    │  Pollution lumineuse    │
│  Ajouter Retirer     │   le ciel), résultat tel          │  Luminosité …           │
│  options du groupe   │   qu'enregistré, ou rapport       │                         │
│                      │                                   │ ── toujours visible ─   │
│ Que faire            │                                   │ Enregistrer sous …      │
│  Préréglage          │                                   │ [Dossier…]              │
│  Composition         │                                   │ contenu du fichier      │
│  Zone du ciel        │                                   │ [Aperçu] [Démarrer]     │
│  ▸ Avancé            │ ligne d'état                      │ [Enregistrer …]         │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Cliquez sur une entrée** de la liste des entrées ou de la liste des
réglages : ses options et une explication apparaissent sous les listes.

**Les préréglages** (au-dessus de la liste des réglages) règlent tout pour un
sujet typique en un clic : **Paysage avec Voie lactée** (figer le sol, ciel
détecté automatiquement, correction de distorsion, pollution lumineuse),
**Filés d'étoiles** (trous comblés) et **Ciel profond (télescope)** (tout le
ciel, extraction du fond, calibration des couleurs, étirement automatique).
Chaque réglage peut encore être changé. Pendant un passage, une barre de
progression sous la vue montre l'étape, le temps écoulé et le temps restant
estimé. À la fin, un petit **rapport** apparaît en haut du panneau de droite :
combien d'images ont été empilées sur combien (écartées et exclues comptées),
les images de calibration, la durée, la taille du résultat et le fichier
enregistré avec sa taille, ou ce qui n'a pas marché. × le ferme.

### 8.1 Démarrage rapide

1. Sélectionnez **Brutes**, cliquez sur **Ajouter…** et choisissez les photos
   d'étoiles (ou tapez le chemin d'un fichier ou d'un dossier dans le champ de
   chemin et appuyez sur Entrée).
2. Sélectionnez **Zone du ciel**, choisissez **Ligne de séparation** et tracez
   une ligne le long de l'horizon dans la vue de l'image de référence, ou
   cliquez sur **◎ Détecter le ciel** et corrigez le masque au pinceau. Les
   étoiles ne sont cherchées que dans le ciel.
3. Cliquez sur **◐ Aperçu rapide** : un petit résultat rapide à partir de 10
   images au plus, pour vérifier les réglages. Rien n'est enregistré.
4. Regardez le cadre en bas à droite, toujours visible : sous **Enregistrer
   sous**, tapez un nom de fichier (ou un chemin complet) ou choisissez l'un des
   noms proposés dans la liste à côté, choisissez le type de fichier dans la
   deuxième liste, et le dossier avec **Dossier…** (par défaut : `stacked.tif` à
   côté de la première image d'étoiles). Si le fichier existe déjà, le nouveau
   s'appelle `stacked_2.tif` et le cadre le signale (**le remplacer** écrit
   par-dessus l'ancien). Un nom que vous tapez ou choisissez est gardé, avec un
   avertissement s'il existe ; **nom libre suivant** ajoute un numéro. C'est
   pareil dans tous les onglets. Une phrase dit ce que
   contiendra le fichier. Une ligne orange (⚠) apparaît s'il n'y a pas assez
   d'espace pour les images ; l'espace nécessaire s'affiche quand la souris
   reste sur **▶ Démarrer**. Cliquez ensuite sur **▶ Démarrer**.
5. Réglez le post-traitement à droite ; le résultat se met à jour aussitôt.
   Cliquez sur **⬇ Enregistrer le résultat…** pour l'enregistrer à nouveau
   avec les nouveaux réglages. Quand le résultat n'est plus celui du
   fichier, *modifié depuis l'enregistrement* apparaît à côté du bouton.

### 8.2 Fichiers d'entrée

| Entrée | Quoi photographier |
|---|---|
| **Brutes** (*Images d'étoiles* en mode simple) | Les prises du ciel : même focale, même ouverture, même exposition. Le RAW est préférable ; TIFF, FITS ou XISF seulement si les données sont encore linéaires (non retouchées). **Normalisation** et **Retirer le gradient de chaque image** : voir sous le tableau. |
| **Image de référence** | L'image sur laquelle les autres sont alignées. Vide = la brute du milieu. Choisissez-en une autre dans la liste à côté de **Image de référence**, ou choisissez une brute dans sa liste et cliquez sur **Utiliser comme référence**. |
| **Darks** (*Images de bruit* en mode simple) | Images noires : bouchon sur l'objectif, même ISO et même temps de pose, prises juste avant ou après les images d'étoiles. Enlèvent le bruit thermique et les pixels chauds. |
| **Offsets** (*Images d'offset* en mode simple) | Pose la plus courte, bouchon sur l'objectif, même ISO. |
| **Flats** (*Images de vignetage* en mode simple) | Images de PLU : une surface blanche uniformément éclairée, même focale et même ouverture. Corrigent les coins plus sombres et les ombres de poussière. |
| **Darks de flat** (*Images dark de flat* en mode simple) | Darks pour les flats : même ISO et même temps de pose que les flats. |
| **Image de premier plan** | Facultatif : une prise du sol depuis la même position du trépied – à l'heure bleue, en pose longue ou à ISO bas. Elle remplace le premier plan empilé (bruité, sombre) sous la zone du ciel. **Accorder la luminosité au sol empilé** l'ajuste au sol empilé ; **Exposition (EV)** l'éclaircit ou l'assombrit à partir de là. Nécessite une zone du ciel. |
| **Sortie** | Se règle sur la ligne **Enregistrer sous** : nom, type et dossier. `.tif` / `.png` (16 bits), `.jpg` (8 bits), ou `.fits` / `.xisf` (virgule flottante 32 bits, linéaire, pour la suite du traitement dans Siril, PixInsight, etc.). |

**Photos en portrait** (appareil tourné) : elles sont empilées droites. Après
les darks et les flats (qui ont besoin de l'orientation du capteur), chaque image
est tournée comme l'indique l'appareil pour l'image de référence. L'aperçu, la
région de ciel que vous tracez et l'empilement enregistré sont droits. Un projet
ou un réglage enregistré avant la version 0.4.1 avec une région de ciel tracée à
la main garde l'ancienne orientation (couchée), pour que la ligne tracée
corresponde toujours.

Toutes les images de calibration sont facultatives. Même quelques darks
aident beaucoup à ISO élevé.

**La normalisation** ramène le ciel de chaque image à celui de l'image de
référence avant de combiner les images : *Additive* décale le niveau de chaque
image (pour un fond qui change : pollution lumineuse, la Lune, le crépuscule),
*Multiplicative* le met à l'échelle (pour d'autres expositions ou nuits ;
l'ancien *Unifier l'exposition*), *Additive avec mise à l'échelle* le décale et
le met à l'échelle de la dispersion de l'image de référence, comme Siril le
fait par défaut pour l'empilement avec rejet. **Retirer le gradient de chaque
image** ajuste avant l'empilement un plan (un gradient du premier ordre, comme
*subsky 1* de Siril) au ciel de chaque image et le retire, en gardant son
niveau : pour une pollution lumineuse qui change d'une image à l'autre, que
l'image empilée ne pourrait plus perdre. Les étoiles et les objets sont exclus
de l'ajustement ; sur les paysages, seule la région du ciel est corrigée.

**Les listes de fichiers :** chaque groupe montre ses fichiers dans une liste
à côté de son nom, des centaines de brutes ne demandent donc aucun défilement.
Choisissez-y un fichier pour le voir dans l'aperçu ; **Retirer** et **Utiliser
comme référence** agissent sur ce fichier, **Vider** vide tout le groupe.

**Les flats bruités** (trop peu nombreux, ou trop sombres dans une couleur,
p. ex. avec une source lumineuse bleue) sont lissés automatiquement ; le
journal le signale, et à quel point ils étaient bruités. Sinon, leur bruit
serait imprimé sur chaque image et deviendrait de fines stries en suivant la
dérive des étoiles.

**Fichiers temporaires :** aucun n'est écrit pour les images intermédiaires.
Les images sont gardées en mémoire ou, si elles prennent plus de la moitié de
la mémoire libre, dans un fichier temporaire dans le dossier de sortie,
supprimé dès la fin du passage (il n'est même pas visible pendant). Le journal
dit lequel. S'il n'y a pas assez de place, le passage s'arrête avec un message
avant de commencer : activez **Demi-taille** (un quart de l'espace) ou
enregistrez la sortie sur un disque plus libre. Les maîtres (dark, offset,
flat) ne sont pas enregistrés non plus.

**Les darks, flats, bias et l'image de premier plan** sont repliés sous **Darks,
flats, premier plan**, avec le nombre de fichiers dans le titre ; le groupe
s'ouvre de lui-même quand de tels fichiers arrivent. **Normalisation** et
**Retirer le gradient de chaque image** sont repliés sous **Uniformiser les
poses**, sous les brutes.

### 8.3 Réglages

**Composition** et **Zone du ciel** sont toujours affichés ; les autres réglages sont sous **Avancé ▸**.
| Réglage | Effet |
|---|---|
| **Composition** | **Aligner les étoiles** : les images sont alignées sur les étoiles et combinées. **Accumulation** en fait la moyenne ; **Meilleurs pixels** (par défaut) écarte les valeurs aberrantes (avions, satellites) ; **Figer le sol** n'aligne que le ciel, ciel et premier plan restent donc nets (nécessite une zone du ciel) ; **Aligner seulement** écrit juste les images alignées. **Filés d'étoiles** : pas d'alignement, le ciel garde la valeur la plus brillante de chaque pixel. **Fondu des filés** : **Apparition** (les filés commencent faibles, l'effet de mouvement de Sequator), **Disparition** ou **Les deux bouts** (effilé comme une comète). **Combler les trous entre images** : les courtes pauses de l'intervalle de l'appareil sont comblées le long du mouvement mesuré des étoiles, les filés sont donc des lignes continues au lieu de tirets. |
| **Zone du ciel** | Où se trouve le ciel. **Tout le ciel** : toute l'image est du ciel (pas de premier plan, p. ex. prises au télescope ou de ciel profond). **Ligne de séparation** : tracez une ligne le long de l'horizon. **Dégradé** : la ligne plus une transition douce. **Masque irrégulier** : peignez le ciel avec le bouton gauche, effacez avec le droit ; **Taille du pinceau** (curseur ou molette). **◎ Détecter le ciel** peint un premier masque d'après la luminosité et les étoiles – approximatif, vérifiez-le donc et corrigez-le au pinceau. Le bord du masque est légèrement adouci, seulement à l'intérieur du ciel, pour que le premier plan ne reçoive rien du ciel (pas de halo le long de l'horizon). **Montrer les étoiles détectées** entoure les étoiles trouvées par le dernier passage dans l'image affichée. |
| **Sigma clipping** | La sévérité du retrait des valeurs aberrantes (bas / haut × σ). 2–3 est habituel ; plus bas en retire davantage mais laisse plus de bruit. Demande au moins 4 images, idéalement 10+. |
| **Rejet des images** | Écarte les images nettement moins bonnes que la typique : nuages ou rosée (étoiles plus faibles), peu d'étoiles, étoiles floues ou allongées (mise au point, vent, trépied heurté). |
| **Conversion RAW** | Balance des blancs (appareil, moyenne de l'image, lumière du jour), dématriçage (AHD par défaut ; DHT ou AAHD donnent souvent moins de bruit chromatique à ISO élevé) et **Demi-taille** (4× moins de pixels, bien plus rapide). **Ignorer l'orientation EXIF** empile les images telles que le capteur les a enregistrées au lieu de les redresser selon la balise de l'image de base : seulement pour une série aux balises erronées ou mélangées (p. ex. appareil pointé droit vers le haut), et avant de dessiner une région de ciel. |
| **Réduire le bruit dynamique** | Trouve et enlève les pixels chauds sans darks. |
| **Retirer les pixels chauds** | Sous la liste des images de lumière, affiché seulement tant qu'aucun dark n'est chargé (activé par défaut). Une solution de secours pour des images sans darks, offsets ni flats : l'alignement transforme chaque pixel chaud en un petit trait coloré. Ce qui ressort au même endroit dans la plupart des images (les étoiles se déplacent entre elles) est retiré de chaque image avant l'empilement ; le journal dit combien. Avec des darks, ce n'est pas nécessaire et ce n'est pas utilisé. `panocli stack --no-hot-pixels` le désactive. |
| **Réduire les effets de distorsion** | Corrige la distorsion de l'objectif qui laisse de courts filés dans les coins des longues séquences : **Objectif**, **Complexe** (ultra grands-angles, réfraction près de l'horizon) ou **Auto**. |
| **Fusionner 4 pixels** | Additionne les pixels par 2×2 : plus lumineux et moins bruité, moitié moins large et haut. |
| **Timelapse** | Empile chaque groupe de N images consécutives en une, ce qui donne une séquence numérotée d'images peu bruitées dans un dossier à côté de la sortie. |

### 8.4 Les vues

L'image est toujours montrée **telle que le fichier la contiendra**, et une
ligne sous les boutons le dit. Des données linéaires (une image FITS ou XISF, ou
un résultat enregistré en **Linéaire**) seraient noires, elles sont donc
éclaircies : la case **Éclaircir à l'écran seulement** le coupe et le remet. Le
fichier n'en est jamais changé.

- **Image de référence** : l'image sur laquelle les autres sont alignées ; la
  zone du ciel se dessine ici. Choisissez un fichier dans la liste d'un groupe
  pour le voir.
- **Résultat** : l'empilement après le post-traitement. Faites glisser pour
  déplacer, molette pour zoomer, **Ajuster** pour tout voir.
- **Rapport des images** : un graphique de chaque mesure par image, chacune
  divisée par sa médiane, pour qu'une mauvaise image ressorte (rouge =
  écartée, bleu = l'image de référence) ; en dessous, une ligne par image
  d'étoiles : étoiles trouvées, taille des étoiles (FWHM), élongation, niveau
  du ciel, lumière (luminosité des étoiles par rapport à l'image de
  référence), erreur d'alignement, si l'image a été utilisée et sinon
  pourquoi. Sous le tableau, le **journal du traitement** : chaque étape du
  passage, ce qu'elle a fait (calibration, zone du ciel, images utilisées,
  distorsion, comblement des trous, premier plan, post-traitement) et sa durée.
  **Cliquez sur une image** dans le graphique ou le tableau pour l'exclure (ou
  la réinclure), puis à nouveau sur **▶ Démarrer**.

### 8.5 Post-traitement

Le panneau de droite s'intitule **Après l'empilement** : ses étapes
s'appliquent dans l'ordre affiché. **Traiter l'empilement** les
applique ; **Enregistrer seulement les empilements bruts** n'enregistre que
les données calibrées et empilées, linéaires, pour Siril ou PixInsight (avec
des filtres, l'empilement de chaque filtre à part).

Appliqué aussitôt au résultat empilé ; **▶ Démarrer** enregistre avec ces
réglages, **⬇ Enregistrer le résultat…** enregistre à nouveau.

Après un empilement complet, **✎ Utiliser dans Post-traitement** et **⇄ Utiliser dans l'Assemblage** apparaissent en haut du panneau de droite.

| Réglage | Effet |
|---|---|
| **Extraction du fond** | Soustrait un modèle lisse du fond du ciel (dégradés dus à la pollution lumineuse, à la Lune, au vignetage) ; le ciel garde son niveau moyen. Pour **Tout le ciel** (ciel profond), le **Modèle** peut être **RBF** : une surface souple passant par des cases d'échantillons du ciel, qui suit plusieurs halos ou un coin lumineux, ce qu'un polynôme ne peut pas ; **Échantillons par ligne** (cases le long du grand côté) et **Lissage** règlent la fidélité ; **Tolérance de la grille** règle jusqu'où une case peut dépasser avant de compter comme un objet (plus haut en garde plus), et **Afficher les échantillons** les marque sur le résultat (vert utilisé, rouge écarté). Les étoiles, galaxies, nébuleuses et la Voie lactée, ainsi que leurs abords, sont écartés des échantillons d'eux-mêmes. Les paysages (autres régions du ciel) utilisent le **Polynôme** du **Degré** choisi. **Force** (aussi dans Post-traitement) règle quelle part du dégradé trouvé est retirée : sur une grande nébuleuse ou galaxie qui remplit l'image, le modèle en prend une partie pour du fond et l'assombrit ; une force plus basse (p. ex. 50 %) en garde davantage. **Fisheye : seulement dans le cercle image** (pour un fisheye circulaire) mesure le modèle seulement dans le cercle image éclairé, trouvé automatiquement, et laisse l'extérieur sombre tel quel, pour que les coins noirs ne le faussent pas. |
| **Calibration des couleurs** | **Auto** : rend le fond du ciel gris neutre et l'étoile moyenne blanche. **Manuel** : sur le résultat, tracez **▭ Zone de fond** sur du ciel vide et **▭ Référence blanche** sur ce qui doit être blanc en moyenne (un champ d'étoiles, une galaxie, une étoile semblable au Soleil) ; **Température** et **Teinte** ajustent en plus. Sans zones, seules température et teinte s'appliquent. |
| **Réduire le bruit chromatique** | Supprime les points et taches de couleur : réduction du bruit par ondelettes sur les couches de couleur seulement, la luminosité reste exactement la même. |
| **Pollution lumineuse** | **Ciel profond** : enlève une lueur lisse. **Irrégulière** : suit la lueur tuile par tuile (dômes de lumière des villes en grand-angle). **Intensité** règle la quantité retirée. Corrigez d'abord le vignetage (flats), sinon c'est pire. |
| **Renforcer la lumière des étoiles** | Fait ressortir les étoiles du fond du ciel sans en amplifier le bruit. |
| **Luminosité automatique** | Place le ciel à un niveau agréable sans écrêter les étoiles les plus brillantes. |
| **Grande plage dynamique** | Comprime les étoiles brillantes et les lumières au lieu de les écrêter. |
| **Tonalité** | **courbe sRGB** (comme un appareil photo), **Étirement MTF** (point noir, tons moyens, point blanc ; automatique ou à la main), **Étirement arcsinh** (facteur d'étirement ; garde les couleurs des étoiles), **Étirement GHS** (hyperbolique généralisé : force, intensité locale, point de symétrie) ou **Linéaire** (sans courbe). Pour arcsinh et GHS, le point noir (et le point de symétrie de GHS) sont mesurés sur le fond du ciel, sauf si vous décochez **Point noir depuis le fond**. |
| **Espace colorimétrique** | sRGB ou Adobe RGB pour la sortie TIFF et JPEG, avec le profil couleur correspondant (ICC) dans le fichier. |
| **Enregistrer : Linéaire / Étirée** | **Linéaire (pour traitement)** : le fichier reçoit la lumière telle que mesurée (après extraction du fond, calibration des couleurs et luminosité), pour l'onglet Post-traitement, Siril ou PixInsight ; elle paraît sombre dans les visionneuses ordinaires, d'où FITS, XISF ou TIFF. **Étirée (pour la visualisation)** : le fichier reçoit l'image telle qu'affichée, prête à être vue et partagée. Tant que vous ne choisissez pas, FITS / XISF reçoivent des données linéaires et TIFF / PNG / JPEG l'image étirée. Quand le fichier reçoit des données linéaires, **Grande plage dynamique**, **Tonalité** et **Espace colorimétrique** sont grisés : ils ne façonnent qu'un fichier étiré. |
| **⇄ Utiliser dans l'Assemblage (panneau de panorama)** | Ajoute le résultat enregistré à l'onglet Assemblage de panoramas, comme un panneau d'un panorama (voir 8.7). |

### 8.6 Projets

**⬇ Enregistrer le projet…** écrit un fichier `.stackproj` avec les listes de
fichiers, la zone du ciel et chaque réglage. **⇪ Ouvrir un projet…** (ou
`panostitch nuit.stackproj`) le restaure. Les fichiers sont retrouvés par leur
chemin complet, ou relativement au fichier de projet si le dossier a été
déplacé.

### 8.7 Panoramas de panneaux empilés

Un panorama de la Voie lactée peu bruité : prenez plusieurs images à chaque
position du panorama (avec un recouvrement entre positions), puis :

1. Empilez les images de la première position (Démarrer), puis cliquez sur
   **⇄ Utiliser dans l'Assemblage (panneau de panorama)**.
2. Remplacez les images d'étoiles par celles de la position suivante, donnez
   un nouveau nom à la sortie, Démarrer, à nouveau **⇄ Utiliser dans
   l'Assemblage (panneau de panorama)** ; et ainsi de suite.
3. Dans l'onglet Assemblage de panoramas, **▶ Exécuter toutes les étapes**
   assemble les panneaux empilés.

Enregistrez chaque panneau en `.tif` ; le même post-traitement pour tous les
panneaux garde leur luminosité et leurs couleurs identiques.

### 8.8 Conseils

- Prenez au moins 10–20 images d'étoiles avec les mêmes réglages, plus 10–20
  darks juste après, sans bouger l'appareil.
- Réglez la zone du ciel avec soin : les arbres et bâtiments comptés comme
  ciel sont flous à cause de l'alignement. **◎ Détecter le ciel** est un bon
  départ, pas le dernier mot.
- Regardez le Rapport des images après un aperçu rapide : le graphique montre
  tout de suite quelles images sont moins bonnes (nuages, vent, rosée).
- Utilisez **Figer le sol** quand le premier plan compte, **Meilleurs pixels**
  sinon.
- Pour traiter dans d'autres programmes, enregistrez en `.fits` et activez
  **Linéaire (pour traitement)**.
- Depuis un terminal, `panocli stack` empile sans la fenêtre ;
  `panocli stack --help` liste ses options (voir [Utilisation sans la fenêtre](#15-utilisation-sans-la-fenêtre)).

### 8.9 Filtres et bande étroite (caméras mono)

Une caméra mono prend la couleur à travers des filtres : L, R, G, B, ou bande
étroite Hα, OIII et SII. Ajoutez toute la nuit comme images de lumière (un
dossier suffit) :

- **Tri :** les fichiers dont l'en-tête FITS (IMAGETYP) ou le nom dit
  *dark*, *flat*, *bias* ou *flat dark* vont d'eux-mêmes dans leurs groupes.
- **Filtres :** chaque image de lumière et chaque flat prend son filtre dans
  l'en-tête (FILTER) ou le nom du fichier (…_OIII_…, …FILTER-Ha…). Sous la
  liste d'entrée, une ligne par filtre montre ses images et les flats et
  darks qu'il reçoit. Pour fixer un filtre à la main, choisissez le fichier
  dans la liste déroulante de son groupe, puis **Filtre de …** dessous (et
  **… pour les … autres sans filtre**).
- **Noms de filtre que le programme ne connaît pas :** un en-tête comme
  *Ha 7nm* ou *Antlia SII 3nm* est lu ; une roue à filtres qui n'écrit que sa
  position (*FILTER = '1'*) affiche une ligne orange par position, *FILTER
  « 1 » : 42 images*, où vous choisissez son filtre une fois pour toutes.
- **Calibration par filtre :** la ligne de chaque filtre montre d'où viennent
  ses flats, darks, bias et flat darks, et chacun est un choix : **Auto** (les
  siens, pris à travers lui, sinon ceux sans filtre), **Propres**, **Communs**
  (ceux sans filtre), **ceux d'un autre filtre** (p. ex. un jeu de flats pris
  avec L pour tous les filtres) ou **Aucun**. Les deux cas fonctionnent donc :
  des flats par filtre, ou un jeu pour tous. Un filtre resté sans flats ou
  darks est affiché en orange. Les darks de plusieurs temps de pose sont
  choisis selon le temps de pose des images de lumière.
- **Peu d'images d'un filtre :** un filtre avec seulement 2 ou 3 images est
  moyenné (rejeter les valeurs aberrantes demande au moins 4 images) ; les
  autres sont empilés comme choisi.

Avec deux filtres ou plus, **Démarrer** empile chaque filtre à part (mono :
un tiers de la mémoire et du temps), aligne les empilements entre eux sur
leurs étoiles (sur Hα, sinon L), les recadre sur la zone que tous couvrent
(sinon les bords montreraient des bandes colorées) et les combine. L'étape
**Combiner les filtres** à droite règle comment :

| Élément | Ce qu'il fait |
|---|---|
| **Palette** | **SHO** (la palette Hubble : SII rouge, Hα vert, OIII bleu), **HOO** (deux filtres, proche des vraies couleurs), **HSO**, **HOS**, **OHS** ; **RGB**, **LRGB** (luminosité de L), **HaRGB** (Hα ajouté au rouge), **HaLRGB**. Seules les palettes que les filtres permettent sont proposées ; une palette qui ne convient pas est remplacée par une qui convient. |
| **Égaliser les niveaux des filtres** | SII et OIII sont souvent plusieurs fois plus faibles que Hα ; chaque filtre est mis à l'échelle pour que son signal lumineux corresponde. Le facteur trouvé s'affiche à côté du filtre (*auto ×2,40*). |
| **Force** de chaque filtre | En plus : renforcez un filtre faible, modérez un fort. |
| **Réduire le vert** | Le fort Hα du SHO tombe dans le vert ; le réduire rend l'image or et bleu. |
| **Réduire le magenta** | Nettoie les étoiles magenta du SHO. |
| **Avancé** | **Code** : trois lettres quelconques pour rouge, vert et bleu (H, O, S, L, R, G, B) ; **Luminance** : depuis les couleurs, l'empilement L, ou synthétique (tous les filtres) ; **Hα dans le rouge**, **Hα dans la luminance** ; **Recadrer sur la zone couverte par tous les filtres** ; **Mélange personnel** : rouge, vert et bleu, chacun comme mélange pondéré des filtres. |

Le résultat suit chaque changement aussitôt, sans réempiler. L'extraction du
fond se fait sur chaque filtre avant la combinaison ; la calibration des
couleurs est désactivée pour les palettes bande étroite (elle lutterait
contre la palette) et activée pour RGB. En plus de l'image couleur,
l'empilement de chaque filtre est enregistré, mono, aligné et recadré comme
elle (*nom_Ha.fits*, *nom_OIII.fits* …). Les empilements faits ailleurs se
combinent dans l'onglet Post-traitement ([Combiner les
canaux](#9-post-traitement)).

**Données mono et filtres.** Le préréglage **Bande étroite / mono
(télescope)** règle toute l'image comme ciel, des images qui ne font que se
décaler et tourner (normalisées entre elles), l'extraction du fond RBF, pas de
calibration des couleurs, l'étirement automatique et une palette qui convient
aux filtres. Dès que les images de lumière sont mono ou portent des filtres,
les réglages qui ne s'appliquent pas sont masqués : calibration des couleurs,
bruit de couleur et espace colorimétrique pour un seul filtre mono (le
résultat est gris), pollution lumineuse, image de premier plan et timelapse
(outils de paysage), ainsi que balance des blancs et dématriçage quand les
images ne sont pas des RAW d'appareil photo. Masquer ne désactive rien, et un
réglage utilisé reste affiché ; **Tout afficher** (en haut du panneau de
droite) ramène tout.

---

## 9. Post-traitement

L'onglet **Post-traitement** fait les
dernières étapes sur une image empilée ou assemblée, pour que vous n'ayez pas
besoin d'un autre programme : rotation et recadrage, étirement des données
linéaires, balance des blancs, lumière, courbes, couleur, bruit, étoiles,
netteté et enregistrement à la taille voulue.
**Charger une image :** **Ouvrir…** (Ctrl+O) ou tapez un chemin et appuyez
sur Entrée ; **✎ Utiliser dans Post-traitement** dans l'onglet Empilement
d'étoiles ; ou **✎ Post-traiter** dans l'assemblage après l'enregistrement
d'un panorama. Les fichiers FITS et XISF sont traités comme des données
linéaires et commencent avec l'étirement automatique ; JPEG, TIFF et PNG sont
traités comme des images finies (sans étirement). **Données linéaires (à
étirer)** change cela à la main.

L'aperçu travaille sur une copie de 2000 px au plus, il suit donc les curseurs
presque aussitôt. **⬇ Enregistrer** traite l'image entière en arrière-plan
avec exactement les mêmes réglages ; les valeurs que le programme mesure
(étirement automatique, fond neutre) sont prises sur l'aperçu, le fichier
enregistré ressemble donc à l'aperçu.

Les étapes s'exécutent toujours dans cet ordre, de haut en bas à gauche :

| Section | Effet |
|---|---|
| **Rotation et recadrage** | ⟲ ⟳ quarts de tour, **Miroir**, **Rotation (°)** de n'importe quel angle (fin près de 0°, comme lacet/tangage/roulis dans l'assemblage), **Supprimer les coins vides** après la rotation, recadrage de chaque côté ou recadrage à une forme (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Fisheye** | Pour un fisheye circulaire. **◯ Trouver le cercle** trouve le cercle image éclairé (coins sombres autour) ; **✎ Tracer le cercle** : appuyez au centre du cercle et faites glisser jusqu'à son bord. Un contour jaune le montre. Hors du cercle, aucun masque ni rendu ne s'applique, et l'extraction du fond, la calibration des couleurs et l'étirement automatique ne mesurent qu'à l'intérieur, pour que les coins noirs ne les faussent pas. **Noir hors du cercle** rend le reste noir (bruit, lueur, le bord de l'objectif). **Désactivé** applique de nouveau tout à l'image entière. |
| **Étirement** (données linéaires) | D'abord **Extraction du fond** et **Calibration des couleurs** (toutes deux facultatives, sur les données linéaires), puis la méthode d'étirement (ci-dessous). L'extraction du fond a deux modèles : **Polynôme**, une surface lisse pour les paysages, et **RBF**, une surface souple passant par des échantillons sur toute l'image, qui suit une pollution lumineuse inégale, pour les images entièrement de ciel (ciel profond, ou un fisheye en mode fisheye). |
| **Balance des blancs** | Sur la lumière linéaire, avant l'étirement. **◎ Mesurer le gris**, puis tracez un rectangle sur quelque chose qui doit être neutre (fond du ciel, un nuage) : les multiplicateurs de couleur en sont déduits. **Fond neutre** rend gris la moitié la plus sombre. **Température** et **Teinte** (−100 … 100) corrigent les dominantes, des légères aux fortes : la température suit les couleurs de la lumière de 2 000 K (lampes au sodium, à −100) à 25 000 K (à 100). Cochez **K** pour la régler en kelvins : la couleur de la lumière pour laquelle l'image est corrigée, p. ex. 3200 K neutralise la lumière des lampes à incandescence et 6500 K ne change rien (le choix vaut pour tous les onglets). Les images finies sont sorties de leur courbe sRGB pour cela puis y sont remises, la balance est donc juste à toutes les luminosités. |
| **Lumière** | **Exposition (EV)**, **Contraste**, **Hautes lumières** (vers 75 %), **Tons moyens** (50 %), **Ombres** (25 %), **Blancs** et **Noirs** (les extrémités), comme dans les éditeurs photo. **Texture** fait ressortir la structure fine (roche, herbe, le grain de la Voie lactée) ou la lisse ; **Clarté** règle le contraste des grandes formes dans les tons moyens (bandes de poussière, nuages) ; **Correction du voile** retire le voile et la lueur de la pollution lumineuse, ou ajoute du voile quand on la baisse. Des valeurs fortes assombrissent beaucoup un voile léger : vérifiez ensuite la couleur du ciel. **Texture**, **Clarté** et **Correction du voile** sont repliés sous *Texture, clarté, correction du voile* (• quand ils servent). |
| **Courbes** | Une courbe pour toutes les couleurs (**RVB**) et une pour chacune : **Rouge**, **Vert**, **Bleu**. Cliquez pour ajouter un point, faites-le glisser pour le déplacer, clic droit pour le retirer. L'histogramme derrière la courbe est celui de ce qui y entre. Un • marque les courbes modifiées. |
| **Couleur** | **Saturation** (0 = noir et blanc) et **Vibrance** (les couleurs ternes plus que les vives). |
| **Mélangeur de couleurs** (dans Couleur) | **Teinte**, **Saturation** et **Luminosité** de huit couleurs, chacune à part : rouge, orange, jaune, vert, bleu-vert, bleu, violet, magenta ; **Tout** montre les trois l'une sous l'autre. Le rail de chaque curseur montre ce qu'il fait de sa couleur. Les couleurs voisines se fondent l'une dans l'autre : pas de bords visibles dans un ciel. **◎ Choisir dans l'image**, puis faites glisser vers le haut ou le bas sur une couleur de l'image : les curseurs des couleurs trouvées à cet endroit bougent. Les zones presque grises ne sont pas modifiées, car la couleur d'un ciel sombre est surtout du bruit. Avec la **Saturation** à 0, les curseurs de luminosité règlent la clarté de chaque couleur en noir et blanc. Un bleu plus sombre et plus saturé donne de la profondeur à un ciel de jour ; un orange moins saturé calme la lueur des lampadaires. |
| **Détail** | **Réduction du bruit** (lisse les zones unies, garde contours et étoiles), **Bruit chromatique**, **Réduction des étoiles** (étoiles plus petites), **Netteté** (0–5) et son rayon (0,5–10 px). Les rayons sont en pixels de l'image entière, l'aperçu correspond donc au résultat enregistré. |
| **Ciel et premier plan** | Des rendus propres au ciel et au premier plan, en plus de tout ce qui précède, à travers un masque (voir plus bas). Les **Masques 3**, **4** et **5** ajoutent des rendus propres là où vous les peignez. **✚ Masque** les ajoute un à un (un masque utilisé est toujours affiché). |

**Méthodes d'étirement :**

| Méthode | Usage |
|---|---|
| **Désactivé** | L'image est déjà finie. |
| **courbe sRGB** | Comme le ferait un appareil photo : pour des données linéaires qui n'ont besoin que du gamma normal. |
| **MTF, automatique** | Point noir juste sous le fond du ciel, tons moyens pour que le fond arrive à la luminosité **Fond** (comme l'AutoStretch de Siril / le STF de PixInsight). **Chaque couleur à part** (par défaut) mesure rouge, vert et bleu séparément, pour que la dominante d'un empilement d'appareil photo ne cache pas l'image ; les données elles-mêmes ne changent pas. **Auto → manuel** continue à la main à partir des valeurs mesurées. |
| **MTF, manuel** | Point noir, tons moyens et point blanc (fonction de transfert des tons moyens). |
| **Arcsinh** | Sinus hyperbolique inverse : étirement fort qui garde la couleur des étoiles. **Facteur d'étirement** 1–10000 ; les empilements profonds au fond faible en demandent plusieurs milliers. |
| **Hyperbolique généralisé (GHS)** | **Étirement ln(D+1)** (force), **Intensité locale b** (à quel point l'étirement se concentre autour du point de symétrie), **Point de symétrie** (là où l'étirement est le plus fort : placez-le sur le fond du ciel), **Protéger les ombres** et **Protéger les hautes lumières** (droite en dessous / au-dessus). |

Pour Arcsinh et GHS : **Inverse** utilise la courbe inverse (comprime au lieu
d'étirer, p. ex. pour défaire un étirement trop fort) ; **Garder la couleur des
étoiles** étire la luminosité et garde la couleur de chaque pixel (désactivé :
chaque couleur à part, ciel plus saturé, étoiles plus pâles) ; **Points du
fond** place le point noir juste sous le fond de la couleur la plus sombre et,
pour GHS, le point de symétrie sur le fond.

**Vue** (au-dessus de l'aperçu) ne change que la façon dont l'aperçu est
montré, jamais l'image enregistrée, comme les modes d'affichage de Siril :
**Linéaire (tel qu'enregistré)**, **Logarithme**, **Racine carrée**, **Au carré**,
**Asinh**, **AutoStretch**, **Égalisation d'histogramme**. Utile pour regarder
dans les ombres ou vérifier le fond sans rien changer. « affichage seul » est
indiqué tant que ce n'est pas Linéaire. En mode Nuit, quand le fichier recevra des données linéaires (**Linéaire (pour traitement)** et FITS, XISF ou TIFF), une ligne orange sous l'état le dit : le fichier ne reçoit que la rotation et le recadrage, le fond, la calibration des couleurs et la balance des blancs, tandis que l'aperçu montre l'aspect final.

**◐ Comparer** (maintenez-le, ou maintenez B) montre le point de départ :
tourné, recadré et étiré, rien de plus.

**Enregistrer** (en bas à droite, toujours visible) : le nom du fichier (un chemin
complet convient aussi), son type et **Dossier…**, une phrase sur ce que
contiendra le fichier avec sa taille en pixels, **⬇ Enregistrer** et
**Enregistrer sous…**. Quand l'image a changé depuis, *modifié depuis
l'enregistrement* y apparaît. Au-dessus, **Taille du fichier** : **Taille**
(réelle, ou un plus grand côté comme 2048 px pour les forums), **Qualité JPEG**
et les données de l'appareil. La mémoire nécessaire s'affiche quand la souris
reste sur **⬇ Enregistrer** ; une ligne orange dit s'il n'y en a pas assez. FITS
/ XISF reçoivent l'image finie (étirée) en virgule flottante 32 bits.

**Garder les réglages pour l'image suivante** (à gauche) donne le même rendu à
plusieurs images, p. ex. les panneaux d'un panorama.

| Touche | Action |
|---|---|
| Ctrl+O | Ouvrir une image |
| Ctrl+S | Enregistrer (sous le nom de fichier affiché) |
| Ctrl+Maj+S | Enregistrer sous… |
| F | Ajuster l'aperçu |
| B (maintenu) | Comparer avec le point de départ |
| Ctrl+Z, Ctrl+Y | Annuler, rétablir |

**Ciel et premier plan** (fermé au départ) : un paysage sous les étoiles
demande souvent de traiter les deux différemment, p. ex. moins de bruit et des
étoiles plus petites dans le ciel, un premier plan plus clair et plus chaud.
Le masque fonctionne comme un masque de calque dans GIMP ou Photoshop : chaque
point peut aller du premier plan (0) au ciel (1) en passant par le gris (les
deux rendus mélangés). Peignez-le avec **✎ Peindre** (bouton gauche = vers le
ciel, bouton droit = vers le premier plan, molette = taille du pinceau) ou
laissez **◎ Détecter le ciel** le trouver (ciel en haut ; corrigez-le au
pinceau ; pour un fisheye circulaire, utilisez **◯ Cercle fisheye**, chapitre
10), avec **Tout le ciel**, **Inverser** et **Vider** pour recommencer. Le
pinceau a une **taille**, une **douceur** (la part de son rayon qui s'estompe :
0 = bord dur, 100 = doux dès le centre ; le cercle intérieur du contour montre
le cœur dur) et une **force** (jusqu'où un trait déplace le masque : à 50 %, un
trait rend le premier plan à moitié ciel ; repasser au même endroit dans un
même trait ne s'additionne pas, un nouveau trait si). Des traits doux et
faibles mélangent les rendus là où ciel et terre se rejoignent
progressivement, p. ex. une lueur sur l'horizon. Choisissez ensuite **Ciel**
ou **Premier plan** et réglez sa lumière, sa température, sa couleur et son
détail. **Montrer le masque** teinte le ciel en bleu, le premier plan en
orange et les gris entre les deux en mélange (toujours affiché en
peignant). Le masque est posé sur l'image elle-même, il reste donc en place
quand vous tournez ou recadrez. Le fichier enregistré reçoit les mêmes rendus ;
un • après le nom de la section indique qu'ils sont utilisés.

Les **masques 3, 4 et 5** (dans la même section, à côté de Ciel et Premier plan) sont vides au départ et ne couvrent rien tant que vous ne les peignez pas. **✚ Masque** les ajoute un à un (un masque utilisé est toujours affiché). Chacun a son propre rendu, appliqué en plus des rendus de l'image entière, du ciel et du premier plan, seulement là où il est peint : p. ex. pour corriger un mauvais dégradé à l'horizon ou éclaircir un arbre. Choisissez le masque à **Régler :**, peignez-le avec le même pinceau (bouton gauche = où son rendu s'applique, bouton droit = effacer) et réglez son rendu ; **Remplir** couvre toute l'image, **Vider** le vide. **Montrer le masque** teinte le masque 3 en magenta, le masque 4 en vert et le masque 5 en rouge. En mode fisheye, aucun masque ne s'applique hors du cercle.

**↶** (annuler) et **↷** (rétablir) (Ctrl+Z, Ctrl+Y ou Ctrl+Maj+Z) reculent et
avancent dans les modifications ; un glissement de curseur ou un coup de
pinceau compte pour une étape, et l'info-bulle du bouton dit ce qu'il annule.

**✂ Recadrer** recadre sur l'image : l'image entière est affichée avec un
cadre ; faites glisser pour tracer un nouveau cadre, tirez ses bords ou ses
coins pour l'ajuster, faites glisser l'intérieur pour le déplacer. Cliquez sur
**✂ Recadrage : terminé** pour voir le résultat. Les boutons de forme et les
curseurs de recadrage de **Rotation et recadrage** règlent le même cadre.

**Préréglages** (en haut, sous l'image) : tapez un nom et **Enregistrer** pour
garder le rendu actuel : étirement, balance des blancs, lumière, courbes,
couleur, détail et les rendus du ciel et du premier plan, mais pas la
rotation, le recadrage ni la taille d'export (ils appartiennent à une image).
**Préréglage** applique un rendu enregistré à l'image ouverte (Ctrl+Z
l'annule) ; **Supprimer** retire le préréglage dont le nom est tapé. Les
préréglages sont gardés dans le dossier de réglages (`presets`).

La **réduction du bruit** travaille par ondelettes : l'image est séparée en
couches de détails fins à grossiers, et dans chacune les petites oscillations
du bruit sont réduites tandis que les étoiles, les bords et les structures
restent. Le bruit est mesuré zone par zone, donc cela fonctionne aussi bien sur
des images linéaires qu'étirées. **Réduction du bruit** traite la luminosité,
**Bruit chromatique** seulement la couleur (la luminosité reste exactement la
même).

**Enregistrer en linéaire.** Quand l'image est linéaire (un étirement est
choisi), **Linéaire (pour traitement)** sous le nom du fichier n'enregistre que
les étapes linéaires : rotation et recadrage, extraction du fond, calibration
des couleurs et balance des blancs, pour la suite du traitement ailleurs.
**Étirée (pour la visualisation)** enregistre tout tel qu'affiché.

**Combiner les canaux** (mode Nuit, en haut à gauche) combine des
empilements mono de plusieurs filtres faits ici ou dans un autre programme
(FITS, XISF, TIFF) : **Ajouter des empilements…**, vérifiez le filtre de
chacun (lu dans l'en-tête ou le nom), puis **◐ Combiner**. Ils sont alignés
sur leurs étoiles, recadrés sur la zone commune, et l'image couleur s'ouvre
comme données linéaires, de sorte que toutes les étapes ci-dessous
s'appliquent. La palette, les forces et Avancé sont ceux de l'onglet
Empilement d'étoiles ([8.9](#89-filtres-et-bande-étroite-caméras-mono)) ; un
changement recombine l'image et garde les autres réglages.

---

## 10. Timelapse

L'onglet **Timelapse** fait une vidéo à
partir d'une séquence d'images : un paysage sous le ciel nocturne pris depuis
un trépied, le ciel tournant au-dessus d'un premier plan immobile. Un zoom lent
ou un travelling façon slider à travers l'image peut lui donner un mouvement
de caméra.

**Projets :** **⬇ Enregistrer le projet…** garde les images, les rendus, le
masque (et le cercle fisheye) et chaque réglage vidéo dans un fichier
`.tlproj` ; **⇪ Ouvrir un projet…** (Ctrl+O) restaure tout, même si le dossier
a été déplacé. Ctrl+S enregistre directement dans le projet ouvert. « Partir
du rendu de l'onglet Post-traitement » est gardé comme interrupteur : il
utilise l'image ouverte à ce moment dans Post-traitement.

**Images :** ajoutez des fichiers ou un dossier ; ils défilent dans l'ordre des
noms de fichier (numérotation de l'appareil). Cliquez sur l'un d'eux pour
l'afficher au centre ; ◀ ▶ les parcourent. Avec des images RAW, **RAW via**
choisit comment elles sont lues : **intégré (rapide)** (par défaut) est rapide
et traite toutes les images de la même façon ; **rawtherapee** applique les
retouches enregistrées dans les fichiers `.pp3` de RawTherapee à côté des
images, mais prend plusieurs secondes par image (environ dix fois plus) ;
**auto** n'utilise RawTherapee que pour les images qui ont un fichier `.pp3`.
L'onglet indique combien en ont un. RawTherapee écrit un `.pp3` pour chaque
photo ouverte dans son navigateur de fichiers, en avoir un ne signifie donc
pas que la photo a été retouchée.

**Image et Aperçu vidéo** (au-dessus de l'image) : **Image** montre l'image
choisie, pour le rendu, le masque et le nettoyage. **Aperçu vidéo** montre la
vidéo telle qu'elle sera : sa forme, le mouvement de caméra,
l'anti-scintillement et le rendu (pas le nettoyage). **▶ Lire** (Espace) la
joue. Les images sont d'abord lues une fois, en petit, en arrière-plan : environ
45 secondes pour 300 images RAW (24 Mpx) sur un PC de bureau. Ensuite, les
changements du rendu, de l'anti-scintillement et du mouvement de caméra se
voient aussitôt.

**Couper les extrémités et écarter des images** (sous l'image) : la bande montre
toutes les images de la séquence ; cliquez ou faites glisser pour aller à l'une
d'elles. **⇤ Commencer ici** et **Finir ici ⇥** écartent tout ce qui précède ou
suit l'image choisie, p. ex. vous en train d'installer l'appareil. **Écarter**
retire une seule image, p. ex. avec une lampe, et **Tout utiliser** les remet
toutes. Les images écartées sont barrées dans la liste et ombrées dans la bande ;
leurs fichiers ne sont pas touchés, et le projet s'en souvient. La ligne fine de
la bande est la luminosité des images telles que prises, la ligne épaisse celle
après l'anti-scintillement : vous voyez ainsi ce qu'il fait.

| Touche | |
|---|---|
| Espace | Lire ou mettre en pause |
| ← → | Image précédente, suivante |
| Début, Fin | Première, dernière image |
| I, O | Commencer ici, finir ici |
| X | Écarter cette image ou la réutiliser |
| F | Image entière à l'écran |

**Rendu :** les mêmes curseurs de lumière et de couleur que dans
Post-traitement (exposition, contraste, hautes lumières, tons moyens, ombres,
blancs, noirs, température, teinte, saturation, vibrance, mélangeur de couleurs), réglés séparément
pour **Toute l'image**, le **Ciel** et le **Premier plan**. Ciel et premier plan
s'ajoutent au rendu de toute l'image, seulement dans leur partie du masque ; •
marque les parties modifiées. L'image choisie montre le rendu (**Montrer le
rendu** ; désactivé, l'image est montrée telle quelle). L'anti-scintillement et
le mouvement de caméra se voient dans l'**Aperçu vidéo**. Les **Masques 3**, **4** et **5** ajoutent des rendus propres là où vous les peignez (vides au départ), p. ex. pour corriger un dégradé à l'horizon ; **Montrer le masque** les teinte en magenta, vert et rouge. **✚ Masque** les ajoute un à un (un masque utilisé est toujours affiché).

**Masque :** comme dans Post-traitement (chapitre 9) : **✎ Peindre**,
**◎ Détecter le ciel**, **Tout le ciel**, **Inverser**, **Vider**, la taille, la
douceur et la force du pinceau, **Montrer le masque**. Un seul masque sert à toutes les images, car sur
trépied le premier plan ne bouge pas.

Pour un timelapse du ciel entier avec un fisheye circulaire pointé vers le
haut, **◯ Cercle fisheye** trouve le cercle image éclairé et fait du ciel un
disque en son milieu ; l'anneau autour (horizon, arbres, lumières) est le
premier plan. **Cercle du ciel** règle quelle part du rayon du cercle est le
ciel, et **Bord du cercle** (% de son rayon) fait de la frontière un dégradé
radial. Corrigez le reste au pinceau, p. ex. un télescope ou une personne qui
entre dans le ciel.

**Vidéo :**

| Réglage | Effet |
|---|---|
| **Anti-scintillement** | Égalise les sauts de luminosité et de couleur entre les images (paliers d'exposition, lumière changeante, la balance des blancs de l'appareil). **Léger** compare chaque image à ses voisines (**Lissage**, en images) ; **Fort** en utilise trois fois plus. Les changements lents comme le crépuscule restent. **La couleur aussi** égalise chaque couleur à part ; **Par zones** le fait sur une grille grossière dans l'image, les changements à grande échelle dans une partie (pollution lumineuse, une lumière qui passe, l'aube d'un côté) sont donc égalisés là où ils se produisent. Les deux fonctionnent avec les objectifs ordinaires et les fisheyes. La mesure lit chaque image une fois de plus. |
| **Partir du rendu de l'onglet Post-traitement** | Chaque image reçoit d'abord les réglages de l'image ouverte dans Post-traitement (étirement, balance des blancs, lumière, courbes, couleur, détail ; pas sa rotation ni son recadrage), puis le rendu réglé ici. Les valeurs mesurées par l'étirement automatique viennent de la première image et servent à toutes, la vidéo ne scintille donc pas. |
| **Travelling (slider)** | Comme si l'appareil roulait sur un slider motorisé : la vidéo montre une partie de l'image plus petite de ce pourcentage (jusqu'à 20 %) et la déplace à travers l'image, **Gauche → droite**, **Droite → gauche**, **Haut** ou **Bas**. Le mouvement est fluide, pas par pas de pixel entier. |
| **Zoom lent** | Zoome lentement sur toute la vidéo ; peut se combiner avec le travelling. |
| **Démarrer et s'arrêter en douceur** | Le mouvement et le zoom accélèrent au début et ralentissent à la fin ; désactivé : même vitesse tout du long. L'aperçu indique où la vidéo commence (clair) et finit (pâle). |

**Nettoyage** (sous Vidéo, en mode Nuit) : chaque image est comparée à ses
voisines ; les images doivent donc se suivre à un rythme régulier.

| Réglage | Ce qu'il fait |
|---|---|
| **Retirer les pixels chauds** | Points brillants au même endroit sur chaque image. Les étoiles bougent, elles restent donc. |
| **Retirer satellites, avions et météores** | Ce qui est brillant dans le ciel sur une seule image est remplacé à partir des images d'avant et d'après, alignées sur les étoiles. Les traînées qui reviennent au même endroit sur l'image suivante peuvent rester. Les météores disparaissent aussi : ne l'activez pas si vous voulez les garder. |
| **Lisser le ciel** | Fait la moyenne du ciel sur 3–9 images alignées sur les étoiles : moins de bruit, moins de scintillement. |
| **Lisser le premier plan** | Fait la moyenne du premier plan immobile sur 3–9 images : moins de bruit. |

**Montrer sur l'image choisie** lit les images voisines et montre le résultat en
quelques secondes ; décochez pour comparer. Le ciel et le premier plan viennent
du masque ; sans masque, ils sont trouvés automatiquement. Avec le nettoyage, la
création de la vidéo prend plus de temps.

**Sortie :**

| Réglage | Effet |
|---|---|
| **Format** | **MP4** (H.264) et **WebM** (VP9) sont faits avec ffmpeg. Installez-le (ffmpeg.org ; Windows : `winget install ffmpeg` ; Linux : le gestionnaire de paquets ; macOS : Homebrew) ou placez-le à côté du programme ; l'onglet indique où il l'a trouvé. **GIF animé** et **Images numérotées** (TIFF ou PNG 16 bits, JPEG) ne demandent rien d'autre. Les GIF de champs d'étoiles sont lourds (environ 1 Mo par image en 720p ; le MP4 est 5 à 10 fois plus petit), ils conviennent donc aux courts extraits. |
| **Images par seconde** | 12–60 images par seconde. |
| **Résolution** | Comme les images, 4K, 1440p, 1080p ou 720p ; jamais agrandi. Jusqu'en 1080p, les RAW sont lus en demi-taille, ce qui est plus rapide et encore assez net. |
| **Forme** | La forme de la vidéo ; l'image y est recadrée et l'aperçu montre le recadrage. **Comme les images** (pas de recadrage), **16:9**, **3:2** et **4:3** (ils suivent l'orientation des images), **1:1 carré** (tout le cercle d'un fisheye ciel entier) ou **9:16 vertical** (téléphones). En 1080p : 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 et 1080 × 1920. Avec un cercle fisheye, l'onglet avertit quand une forme coupe une partie du ciel. Avec des images d'un fisheye circulaire, la forme passe d'elle-même en 1:1, tant que vous n'en choisissez pas une. |
| **Qualité** | Pour MP4, WebM et les images JPEG : plus haut = meilleure image, fichier plus gros. |
| **Lire en avant, puis en arrière** | Les images à nouveau à l'envers à la fin, la vidéo boucle donc sans à-coup. |
| **Garder la dernière image** | Garde la dernière image affichée quelques secondes. |

Sous les réglages : combien d'images, la durée de la vidéo et sa taille en
pixels. **▶ Créer la vidéo** reste visible en bas à droite. Elle se crée en arrière-plan, jusqu'à huit images à
la fois (moins quand la mémoire manque), avec une barre de progression (temps
écoulé et restant) et **✖ Annuler** (rien n'est conservé). Un rapport montre
ensuite les images, la taille de la vidéo, la cadence et la durée, le temps
mis et le fichier avec sa taille, ou ce qui n'a pas marché. Par exemple, 69
images RAW (24 Mpx) sont devenues un MP4 1080p avec anti-scintillement en
environ une demi-minute sur un PC de bureau.

---

## 11. Fichiers RAW

Pris en charge : **Canon CR2 et CR3, Nikon NEF et NRW, Sony ARW et SRF, DNG,
Fuji RAF, Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW**, et d'autres.
La prise en charge exacte des appareils dépend du décodeur ; l'intégré connaît
la plupart des appareils des deux dernières décennies, LibRaw (s'il est
installé) environ 1250.

**RAW via** choisit le décodeur :

| Option | Décodeur | Caractère |
|---|---|---|
| **auto** | le premier qui fonctionne, dans l'ordre ci-dessous ; RawTherapee d'abord si la photo a un fichier `.pp3` | recommandé |
| **built-in** | le décodeur propre au programme | toujours disponible, rapide ; rendu neutre avec les couleurs et la balance des blancs de l'appareil et sans éclaircissement automatique, toutes les images gardent donc la même exposition |
| **libraw** | `dcraw_emu` (LibRaw) | proche de l'intégré ; pour les appareils que l'intégré ne connaît pas |
| **rawtherapee** | `rawtherapee-cli` | **utilise vos retouches RawTherapee** enregistrées dans `photo.NEF.pp3` ; sinon le rendu par défaut de RawTherapee |
| **darktable** | `darktable-cli` | le rendu par défaut de darktable (avec correction d'objectif si disponible) ; le plus lent |
| **dcraw** | `dcraw` | solution de secours ; ne lit pas le CR3 |

Seul l'intégré est toujours disponible ; les autres apparaissent quand le
programme est installé sur votre ordinateur. L'empilement d'étoiles a besoin de
données linéaires, il n'utilise donc que built-in, libraw ou dcraw.

Les décodeurs externes écrivent une image 16 bits dans un dossier temporaire
supprimé ensuite. Rien n'est écrit à côté de vos photos.

**Astuce :** pour des couleurs cohérentes dans tout le panorama, utilisez les
mêmes retouches (le même profil `.pp3`) pour toutes les images, ou utilisez
**built-in** et corrigez les couleurs ensuite.

---

## 12. Fichiers FITS (astronomie)

Les fichiers terminés par **`.fits`, `.fit` ou `.fts`** sont lus directement,
sans logiciel supplémentaire. Pris en charge :

| Contenu | Exemples | Lecture |
|---|---|---|
| **Entiers 8, 16, 32 et 64 bits, flottants 32 et 64 bits** | captures de caméra, résultats d'empilement | mis à l'échelle 0…1 (16 bits non signé : 0…65535) |
| **Couleur (3 plans)** | résultats empilés de Siril, PixInsight, DSS | en RVB |
| **Mono** | caméras monochromes, filtres seuls | en gris |
| **Brut de caméra couleur (Bayer)** | images de ZWO, ToupTek, QHY… avec un en-tête `BAYERPAT` (RGGB, BGGR, GRBG, GBRG) | dématricées ; avec **RAW en demi-taille** un pixel couleur par cellule 2×2 (rapide, propre), sinon interpolées en taille réelle |
| **Ordre des lignes** | `ROWORDER` = `TOP-DOWN` ou `BOTTOM-UP` (le défaut FITS) | l'image est affichée dans le bon sens |

Non pris en charge : **les fichiers compressés par tuiles (`.fz`)**.
Décompressez-les d'abord, p. ex. avec `funpack`. Les parties supplémentaires
d'un fichier (tables, profils ICC) sont ignorées ; la première image est
utilisée.

**Remarques pour les mosaïques de ciel profond :**

- Utilisez le préréglage **mosaïque de ciel profond**. Les tuiles au télescope
  ne font que se décaler et tourner (rotation de champ), ce que le modèle de
  *similitude* décrit exactement.
- **Les tuiles empilées et calibrées** s'assemblent le mieux. Les images
  courtes isolées ont peu d'étoiles visibles et beaucoup de bruit.
- Les images brutes de caméras couleur ne sont pas équilibrées en blanc, elles
  paraissent donc vertes ; l'étirement ne change pas l'équilibre des couleurs.
- Enregistrez en **FITS** pour continuer le traitement (extraction du fond,
  calibration des couleurs, étirement final) dans Siril ou PixInsight. La
  sortie FITS garde les valeurs linéaires.

**Matrice de filtres couleur.** Les images des caméras astro couleur sont
débayérisées selon le motif indiqué par leur en-tête (BAYERPAT). Dans
Empilement d'étoiles, **Conversion RAW** (Avancé) → **Matrice de filtres
couleur (FITS / XISF)** le règle à la main : **Depuis le fichier**, un motif
(RGGB, BGGR, GRBG, GBRG) pour les fichiers qui n'en ont pas, ou **Mono (sans
débayérisation)** pour une caméra mono dont les fichiers en indiquent un.
**Demi-taille** débayérise en super-pixels : un pixel couleur par 2×2, sans
interpolation. Les images mono sont enregistrées en un seul plan en FITS et
XISF.

---

## 13. Enregistrer

Cliquez sur **⬇ Enregistrer le panorama…** et choisissez un nom de fichier. Le
type de fichier suit l'extension :

| Extension | Résultat |
|---|---|
| `.tif` / `.tiff` | 16 bits par canal, le mieux pour la retouche ensuite ; enregistré **tel qu'affiché** (avec exposition et étirement) |
| `.png` | 16 bits par canal ; tel qu'affiché |
| `.jpg` | 8 bits par canal, fichier plus petit ; tel qu'affiché |
| `.fits` / `.fit` / `.fts` | virgule flottante 32 bits, trois plans de couleur ; **linéaire** (exposition et facteurs de luminosité appliqués, mais **sans étirement** ni écrêtage), pour les logiciels d'astronomie |

**Format** (au-dessus de **Taille de sortie**) choisit le type. **automatique**
suit les photos et indique ce qu'il choisit : JPEG si toutes les photos sont en
JPEG (téléphones), FITS ou XISF si toutes les images le sont, sinon TIFF
16 bits. La boîte d'enregistrement propose les mêmes types (sous Windows dans
*Type*) ; un nom saisi sans type reçoit celui choisi.

**Taille de sortie** (au-dessus du bouton d'enregistrement) fixe la taille du
panorama enregistré, en % de la pleine résolution des photos ; la ligne en
dessous indique la taille en pixels (après un aperçu). Les boutons ¼, ½
et complet sont des raccourcis (**Taille de sortie 2×** est à l'étape 4, sous **Avancé**). 100 % garde tout le détail ; les RAW chargés
avec **RAW en demi-taille** sont relus en taille réelle à l'enregistrement, ce
qui demande plus de temps et de mémoire. 50 % ou 25 % donnent vite un fichier
plus petit ; au-delà de 100 %, on agrandit (sans nouveau détail). Sous 100 %, chaque pixel du panorama est la moyenne des pixels des photos qu'il couvre : un panorama plus petit est donc aussi moins bruité, pas seulement plus petit. Une vue Mercator ou cylindrique agrandit toutefois le ciel vers le haut : en haut, les photos sont montrées à leur taille ou plus grandes même à 25–50 %, le ciel n'y devient donc pas plus lisse.

Quand des parties du panorama seraient agrandies au-delà des pixels de
l'appareil (plus de 1,25×, sur plus de 2 % de la surface), une ligne orange ⚠
sous la taille indique de combien : plus douces et plus bruitées à ces
endroits, et un fichier plus gros sans plus de détails. Une taille plus petite
aide ; pour un panorama jusqu'au zénith, la projection stéréographique ou
fisheye agrandit le haut du ciel bien moins que Mercator, cylindrique ou
sphérique.

Sous la taille, une estimation indique la mémoire nécessaire à
l'enregistrement et la taille possible du fichier, à côté de ce qui est libre.
Elle devient orange (⚠) quand cela ne tient pas ; survolez-la pour savoir quoi
faire. L'enregistrement refuse alors avec le même conseil au lieu de remplir la
mémoire, ce qui bloquerait tout l'ordinateur. Le chargement s'arrête tôt, avec
un message, quand la mémoire est presque pleine.

Un grand panorama est calculé par bandes de lignes quand il ne tient pas d'un
seul bloc en mémoire ; la ligne d'état compte alors les bandes. Seul le
panorama fini est gardé entier, dans le format du fichier (3 octets par pixel
en JPEG, 6 en TIFF et PNG 16 bits), et les photos relues en taille réelle sont
gardées en demi-précision. Un TIFF 16 bits de 20 000 × 8000 px demande ainsi
environ 1 Go plus une bande et les photos, là où il en fallait environ 8 Go.
Avec la fusion **intelligent**, chaque bande est calculée avec un peu de
recouvrement, les bandes se raccordent donc sans marche visible.
L'enregistrement n'utilise jamais plus de 85 % de la mémoire.

Les panoramas de plus de 60 000 px de large ou de haut sont refusés. Cela
signifie presque toujours qu'une paire est mal appariée ou que la projection ne
convient pas ; essayez cylindrique ou sphérique.

Pendant que l'assemblage travaille, la ligne d'état affiche le temps écoulé.
Après l'enregistrement, un petit **rapport** sous le bouton d'enregistrement
résume : combien de photos sont dans le panorama (et combien n'ont pas été
appariées), le temps d'assemblage (chargement, appariement et aperçus depuis
l'ajout de la première photo), le temps d'enregistrement, la taille en pixels
et le fichier avec sa taille, ou l'erreur en cas d'échec. × le ferme.

**Linéaire ou étirée.** Au-dessus de **Enregistrer le panorama…**,
**Linéaire (pour traitement)** enregistre le panorama sans étirement (avec
l'exposition et les facteurs de luminosité), pour les logiciels d'astronomie,
et **Étirée (pour la visualisation)** tel qu'affiché. Tant que vous ne
choisissez pas, FITS et XISF sont linéaires et TIFF, PNG et JPEG étirés. Les
données linéaires demandent beaucoup de niveaux : enregistrez-les en FITS, XISF
ou TIFF, pas en JPEG ou PNG. Pour JPEG et PNG, le choix n'est pas proposé : ils sont toujours enregistrés tels qu'affichés.

**Ce que vous voyez et ce qui est enregistré.** Un fichier linéaire contient
la lumière telle que mesurée : bien pour la suite du traitement, mais presque
noir dans les visionneuses ordinaires. Pour que l'écran ne trompe pas :

- **Vue : Tel qu'enregistré** (par défaut dans Panorama ; l'Empilement d'étoiles la montre toujours) montre ce
  que contiendra le fichier. Un fichier linéaire est montré éclairci pour
  l'écran seulement ; le fichier reste linéaire.
- Une ligne sous l'image dit ce que contiendra le fichier : l'image étirée ou
  les données linéaires.
- Les autres entrées de **Vue** (les modes d'affichage de Siril) ne changent
  que l'écran. Tant que l'une est choisie, la note orange **affichage seul** reste à
  côté.
- Quand le fichier recevra des données linéaires, ce qui n'y serait pas est
  grisé : **5 · Étirement** dans Panorama, **Grande plage dynamique**, **Tonalité** et **Espace colorimétrique** dans
  l'Empilement d'étoiles. Le Post-traitement montre une ligne orange à la
  place, car son aperçu montre l'aspect final.
- Pour enregistrer l'image telle que vous la voyez, choisissez **Étirée (pour la visualisation)**.

**Profil couleur et données de l'appareil.** Les fichiers TIFF, PNG et JPEG
contiennent un profil couleur (ICC), si bien que les éditeurs et visionneuses
comme darktable, GIMP ou Lightroom les affichent avec les bonnes couleurs. Une
image garde l'espace colorimétrique de ce dont elle est faite : un empilement
en Adobe RGB reste en Adobe RGB (voir 8), une photo de téléphone en Display P3
reste en Display P3. Les photos RAW et les photos sans profil donnent du sRGB,
les données linéaires de photos FITS ou XISF du sRGB linéaire (du sRGB une
fois étirées) ; un panorama de photos aux profils différents est en sRGB. Les
images contiennent aussi les données de l'appareil (EXIF) de la photo de
référence : appareil, objectif, temps de pose, ouverture, ISO, focale, date et
heure ; le panorama est marqué comme droit et créé par PanoStitch. Le
post-traitement conserve l'espace colorimétrique et les données de l'appareil
du fichier ouvert. Les empilements ne contiennent que le profil. FITS et XISF
gardent leurs propres mots-clés d'astronomie.

Décochez **Données de l'appareil (EXIF)** au-dessus du bouton Enregistrer
(Panorama et Post-traitement) pour enregistrer sans elles. La **position GPS**
enregistrée par l'appareil ou le téléphone n'est incluse que si sa propre case
est cochée, pour qu'une image partagée ne révèle pas le lieu. Les deux choix
sont mémorisés.

---

## 14. Dépannage

| Problème | Que faire |
|---|---|
| **Aucune fenêtre n'apparaît** | Sous Windows, un message en donne la raison ; sous Linux et macOS, lancez le programme depuis un terminal et lisez l'erreur. La fenêtre demande OpenGL 2.0 ou plus récent : mettez à jour le pilote graphique (sur les vieux PC, celui du fabricant de la puce graphique). |
| **Le programme s'est fermé de façon inattendue** | Au démarrage suivant, la ligne d'état le signale. Les détails sont dans `crash.log` dans le dossier de réglages (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`) ; joignez-le quand vous signalez le problème. |
| **Commandes coupées sur le côté** | Élargissez en faisant glisser le bord entre un panneau latéral et l'image. |
| **« Occupé – attendez… »** | Une étape est encore en cours ; attendez que la ligne d'état change. |
| **Une image est ignorée au chargement** | La ligne d'état indique le fichier et la raison. Pour un RAW, essayez un autre convertisseur dans **RAW via**. Pour un FITS `.fz`, décompressez d'abord le fichier. |
| **Le panorama est presque noir** | Photos : cliquez sur **Exposition automatique** ou montez **Exposition (EV)** (les photos de nuit demandent souvent +1,5 à +4), ou retouchez les photos dans RawTherapee (leurs fichiers `.pp3` sont alors utilisés). FITS et autres données linéaires : cliquez sur **Étirement automatique**. |
| **Les images FITS paraissent noires ou blanches au chargement** | L'étirement automatique au chargement se base sur toutes les images FITS ; une image très sur- ou sous-exposée peut le fausser. Retirez ces images, puis cliquez sur **Étirement automatique** (ou **Réinitialiser l'étirement** et réglez à la main). |
| **Les images FITS paraissent vertes** | Les images brutes de caméras couleur ne sont pas équilibrées en blanc. Empilez-les et calibrez les couleurs d'abord, ou corrigez la couleur du résultat dans un logiciel d'astronomie. |
| **Peu de points clés jaunes** | Baissez le **Seuil des coins** ; montez **Points clés max.** ; montez **Taille de détection (px)**. |
| **Points clés surtout sur l'herbe, le ciel ou le bruit** | Montez **Débruitage (σ px)** à 2–3. |
| **Images marquées `NON RELIÉE`** | Regardez-les : chevauchent-elles vraiment une autre image ? Photos à main levée (téléphone) : choisissez le préréglage **à main levée / téléphone / intérieur** et **Apparier** de nouveau. Montez **Test du ratio** (0,85–0,9) et **Distance max.** (0,4), baissez **Inliers min.**, montez **Débruitage (σ px)**, puis **Apparier** à nouveau. Si cela échoue encore, activez **montrer les images non reliées** et placez-les avec **Ctrl+glisser**. |
| **Un trou au zénith, ou des images de ciel seul non reliées (`NON RELIÉE`)** | Utilisez les fichiers RAW (leur focale et leur heure de prise sont nécessaires), gardez **toutes les paires** et cliquez de nouveau sur **Apparier** : les images de ciel seul sont alors appariées par leurs étoiles. Chaque image de ciel a besoin de quelques dizaines d'étoiles et d'un bon recouvrement avec ses voisines. |
| **Rangées vers le bas (ou le nadir) non reliées** | Le sol photographié de près se décale au moindre mouvement de l'appareil (parallaxe), et l'herbe de nuit est sombre et n'est presque que du bruit. Les photos laissées de côté sont essayées une seconde fois d'elles-mêmes, avec les détails faibles des zones sombres. S'il en reste encore : prenez les rangées du sol avec une tête panoramique qui tourne autour de l'objectif, ou masquez le nadir après coup. |
| **Nuages, eau ou autres choses qui bougent** | Ils changent d'une prise à l'autre et ne peuvent pas être appariés de façon fiable (les images ne montrant que des nuages restent en général non reliées). Photographiez ces parties vite, l'une après l'autre, ou placez-les à la main. |
| **Une mauvaise paire est utilisée** (lignes dans tous les sens, images au mauvais endroit) | Sélectionnez-la dans le menu **Paire** et cliquez sur **Écarter la paire**. Avec **affiner** activé, la plupart de ces paires sont rejetées automatiquement. |
| **Fantômes (objets dédoublés)** | Gardez **affiner** activé et utilisez **Fusion → intelligent** (par défaut). Les problèmes restants viennent de choses qui ont changé entre les prises (p. ex. une lampe allumée sur une seule photo), ou de la **parallaxe** : les objets proches se décalent par rapport au fond quand l'appareil ne tourne pas autour de son objectif (le « point nodal »). |
| **Marches de luminosité visibles** | **◌ Vignetage** (bandes dans un ciel clair) ou **Égaliser**, puis affinez image par image avec **Luminosité (sél.)**. Taches de couleur différente : **Égaliser** (il égalise aussi la couleur). |
| **Un raccord où une photo est plus claire d'un côté** | **◌ Vignetage** avec **Dégradés par photo** activé : le ciel s'est éclairci pendant la prise de vue (lumières d'une ville, aube, lune), ou un reflet. |
| **Horizon courbé** | Ajustez **Tangage (°)** (et **Roulis (°)** s'il penche). |
| **Haut ou bas très étiré** | Utilisez la projection **sphérique** ; la ligne d'état la propose quand le panorama monte ou descend très loin. |
| **Panorama comprimé ou étiré** | Ajustez **Focale (× auto)**. |
| **Panorama énorme et déformé** | Une mauvaise paire (vérifiez les paires), ou utilisez **sphérique** / **cylindrique** au lieu de rectilinéaire. |
| **Lent ou mémoire insuffisante** | Activez **RAW en demi-taille** avant le chargement ; baissez **Taille de l'aperçu (px)**. Les images en pleine résolution demandent environ 12 octets par pixel chacune, environ 300 Mo pour une image de 24 Mpx (75 Mo en demi-taille). Avec beaucoup d'images, l'appariement *toutes les paires* prend plus de temps ; *grille* est plus rapide si vous connaissez la disposition. Quand l'enregistrement demande plus de mémoire qu'il n'en reste, le message indique quelle **Taille de sortie** convient. |
| **Le recadrage automatique ne garde qu'une fine bande** | Le panorama est courbé. Redressez-le d'abord avec **Tangage (°)** et **Roulis (°)** (et choisissez une projection adaptée), puis **Recadrage automatique** à nouveau. |
| **Un projet s'ouvre sans certaines images** | La ligne d'état liste les fichiers manquants. Ils ont été déplacés ou renommés, et pas avec le fichier de projet. Remettez-les en place, ou ajoutez-les à nouveau et appariez. |
| **Annuler ne fait rien** | L'annulation porte sur des changements stabilisés ; attendez un instant après le dernier changement. Pendant une étape (*Occupé*), l'annulation attend. |
| **Tout est lent** | Activez **RAW en demi-taille** avant le chargement (RAW et FITS de caméras couleur) ; baissez **Taille de l'aperçu (px)**. Dans l'onglet d'empilement, **Demi-taille** sous Conversion RAW. |

---

## 15. Utilisation sans la fenêtre

`panocli` (`panocli.exe`) fait ce que font les onglets, sans fenêtre : sur un
serveur, par SSH, dans un script ou pour une série de panoramas pendant la
nuit. Il exécute le code même de la fenêtre, les résultats sont donc les
mêmes, et il ne modifie jamais les réglages de la fenêtre. `panocli --help`
liste les commandes, `panocli COMMANDE --help` les options de l'une d'elles.
La progression s'affiche dans le terminal (`--quiet` : rien) ; le code de
sortie vaut 0 quand le fichier a été écrit, 1 avec un message d'erreur sinon.

| Commande | Ce qu'elle fait |
|---|---|
| `panocli pano IMAGES…` | Un panorama, comme l'onglet Panorama (images, un dossier ou un `.ppr`). |
| `panocli stack LIGHTS…` | Empilement d'étoiles, comme l'onglet Empilement d'étoiles (aussi `panostack`). |
| `panocli combine EMPILEMENTS…` | Des empilements mono de plusieurs filtres combinés en couleur (Post-traitement, Combiner les canaux). |
| `panocli finish IMAGE` | Post-traitement : un préréglage enregistré, étirement, lumière, couleur, taille. |
| `panocli timelapse IMAGES…` | Une vidéo timelapse (MP4, WebM, GIF) ou des images numérotées. |
| `panocli run PROJET` | Un projet enregistré, réalisé comme dans la fenêtre (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramas :**

```
panocli pano photos/ -o pano.tif                          # toutes les images d'un dossier
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o voie_lactee.tif
panocli pano photos/ --size 50 --save-project pano.ppr -o petit.jpg
panocli run pano.ppr -o pano.tif                     # un projet préparé dans la fenêtre
```

`--preset` day, handheld, astro, deep-sky, macro ou scan ; `--projection` l'une des
[Projections](#6-projections) (p. ex. `cylindrical`, `fisheye`,
`little_planet`) ; `--blend` smart, feather, seam ou average ; `--yaw`,
`--pitch`, `--roll` en degrés ; `--auto-horizon` ; `--no-even-out` (garder la luminosité et la couleur des photos telles que prises) ; `--vignetting` (avec les
dégradés par photo, `--no-gradients` sans), ou `--corners EV` à la main ;
`--crop` (recadrage automatique) ; `--fill` (remplir les zones vides) ;
`--size POURCENT` ; `--no-solve` (sans résolution astrométrique). `--pairs` affiche chaque paire d'images : points appariés, inliers, et si elle a été acceptée ou pourquoi pas. Un projet
garde ses appariements et ses réglages (une option donnée ne change que le sien) ; `--rematch` apparie de nouveau. Les données de l'appareil (EXIF) des photos vont dans le panorama : `--no-exif` les omet, `--gps` garde aussi la position GPS (`finish` accepte les deux mêmes options ; les cases de la fenêtre ne comptent pas ici).

`--pre-ev EV`, `--pre-temperature X` (−100…100, ou en kelvins : `5500K`) et `--pre-tint X` pré-retouchent
chaque photo avant l'assemblage (voir [Pré-retouche des photos](#41-images)) ; les groupes d'un projet gardent la leur. `--ignore-orientation` : comme **Ignorer l'orientation EXIF** (un projet garde son choix). `--pre-hot-pixels` retire les pixels chauds, `--remove-trails` trouve les traces de satellites et d'avions et les recouvre ; la taille de sortie est signalée quand elle agrandit des parties du panorama.

**Empilement d'étoiles :**

```
panocli stack --preset milky-way --darks darks/ -o nuit.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o filees.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/
panocli stack --preview lights/                          # vérification rapide, rien n'est enregistré
```

Tous les réglages de l'onglet ont leur option : les préréglages
(`milky-way`, `trails`, `deep-sky`, `narrowband`), les images de calibration,
la région du ciel (`--horizon`, `--auto-sky`, `--all-sky`), le rejet, la
normalisation, l'extraction du fond (`--bgx`, `--bg-model rbf`,
`--bg-strength`), l'étalonnage des couleurs, l'étirement et, pour les
filtres : `--filter 1=Ha` (une roue à filtres qui n'écrit que sa position),
`--palette SHO`, `--strength SII=2`, `--green`, `--magenta`,
`--cal OIII:flats=Ha` (la calibration d'un filtre prise d'un autre),
`--plain` (les empilements seuls, sans image couleur). `--ignore-orientation` empile les images telles que le capteur les a enregistrées. Les options données avec `--preset` modifient le préréglage, dans n'importe quel ordre (`--preset milky-way --mode accumulation` accumule). Le rapport des images
et le journal du traitement s'affichent à la fin. `panostack` est la même
commande (`panostack OPTIONS LIGHTS…`).

**Combiner, post-traiter, timelapses :**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine rouge.fits=R vert.fits=G bleu.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "Mon rendu de nuit" --long-edge 2048 -o forum.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o resultat.tif
panocli timelapse images/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o nuit.mp4
```

Le filtre d'un empilement vient de son mot-clé FILTER ou de son nom, ou est
donné après `=`. `--preset` utilise un préréglage enregistré dans l'onglet
Post-traitement ; `--look FICHIER` lit un fichier de préréglage. Le format du
timelapse suit le nom de sortie (`.mp4`, `.webm`, `.gif`, sinon des images
numérotées) ; MP4 et WebM demandent ffmpeg.

Autres options de `finish` : `--texture`, `--clarity` et `--dehaze` (−1 … 1), `--temperature` (−100 … 100, ou en kelvins comme `3200K`) et `--tint` (−100 … 100), `--mix COULEUR=TEINTE,SATURATION,LUMINOSITÉ` (le mélangeur de couleurs, −100 … 100 chacun ; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` ou `magenta` ; à répéter pour plusieurs couleurs), `--sharpen` (0 … 5) avec `--sharpen-radius`, `--bg-rbf` (le modèle RBF pour `--bgx`), et `--fisheye` pour le mode fisheye : sans valeur, le cercle image est trouvé dans l'image, ou donnez-le sous la forme `CX,CY,R` (fractions de la largeur) ; `--fisheye-black` rend l'extérieur noir. Pour l'empilement, `--bg-fisheye` mesure le fond seulement dans le cercle image.

**Mouvement de caméra et extrémités coupées d'un timelapse :** `--zoom` et `--pan` sont en pourcentage, comme dans l'onglet (`--zoom 10` ; une valeur jusqu'à 0.5 est lue comme une fraction, `0.1` vaut donc aussi 10 %). `--skip-first N` et `--skip-last N` écartent les N premières et dernières images.

**Nettoyer un timelapse avec ses images voisines** (dans l'onglet Timelapse : **Nettoyage**, chapitre 10) : `--hot-pixels` retire les pixels chauds (points brillants au même endroit dans chaque image) ; `--remove-trails` retire du ciel les traînées d'avions, de satellites et de météores ; `--sky-frames N` moyenne le ciel sur N images alignées sur les étoiles (3, 5, 7 ou 9 : moins de scintillement des étoiles et de bruit du ciel), `--foreground-frames N` le premier plan sur N images (moins de bruit). `--sky-mask FICHIER` donne le ciel pour cela (blanc = ciel, noir = premier plan, gris = mélange ; toute taille) ; sans lui, le ciel est trouvé automatiquement.

**Moins de mémoire :** un serveur, un ordinateur partagé ou un conteneur
peuvent donner au programme moins de mémoire que la machine n'en a. Les
limites des conteneurs (cgroups de Linux) sont respectées d'elles-mêmes ;
`PANOSTITCH_MAX_MEMORY=6` limite le programme à 6 Go sur tout système (aussi
dans la fenêtre). Les images sont alors chargées moins à la fois, et un
fichier trop grand pour être enregistré indique quelle taille de sortie
convient.

**Assembler depuis votre propre programme Rust :** ajoutez PanoStitch comme
dépendance (`panostitch = { path = "…/PanoStitch" }` dans votre `Cargo.toml`),
puis :

```rust
use panostitch::io;
use panostitch::stitcher::{self, Projection, StitchParams};

fn main() -> Result<(), String> {
    let paths = vec!["a.NEF".to_string(), "b.NEF".into(), "c.NEF".into()];
    let p = StitchParams { projection: Projection::Spherical, ..Default::default() };
    let pano = stitcher::stitch_files(&paths, &p, true, &mut |m| println!("{m}"))?;
    io::save_panorama("pano.tif", &pano)
}
```

`examples/scripted.rs` est un exemple complet
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(paths, params, raw_half, log)` charge et assemble ;
`stitch(images, params, log)` assemble des images déjà en mémoire.
Les champs de `StitchParams`, avec leurs valeurs par défaut :

| Champ | Par défaut | Signification |
|---|---|---|
| `layout` | Layout::All | quelles paires apparier : `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (toutes les images), `false` | disposition en grille |
| `refine` | `true` | affinage global |
| `feature_scale` | `0.5` | échelle de détection |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | n'importe laquelle des [Projections](#6-projections), p. ex. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | mode fondu : plus haut = transitions plus étroites |

**Mosaïque FITS avec un TIFF étiré et un résultat FITS linéaire :**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // linéaire
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Empilement d'étoiles depuis le code : remplissez un `stacker::StackConfig` (à
partir de `StackConfig::default()`) et appelez
`stacker::stack(&config, false, &progress, None)`.

---

## 16. Fichiers

| Fichier | Rôle |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | Le programme (la fenêtre). |
| `panocli` (`panocli.exe`) | Tout en ligne de commande, sans fenêtre (`panocli --help`). |
| `panostack` (`panostack.exe`) | Empilement d'étoiles en ligne de commande (`panostack --help`, la même chose que `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Vos fichiers de projet (où que vous les enregistriez). |
| `ui.toml` dans le dossier de réglages | Les interrupteurs d'apparence et la langue (voir [Lancer le programme](#12-lancer-le-programme)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` dans le dossier de réglages | Les réglages gardés pour la session suivante, les projets récents, le dossier où s'ouvrent les boîtes de dialogue. Supprimez-les pour repartir de zéro. |
| `docs/manual_fr.md` | Ce manuel (français). |
| `docs/manual_en.md`, `docs/manual_cs.md`, `docs/manual_de.md`, `docs/manual_es.md`, `docs/manual_pl.md` | Le manuel en anglais, tchèque, allemand, espagnol et polonais. |

Code source (pour compiler le programme vous-même) :

| Chemin | Contenu |
|---|---|
| `Cargo.toml` | Le projet et les bibliothèques qu'il utilise. |
| `src/image.rs`, `src/io/` | Images ; chargement et enregistrement (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Assemblage : points clés, appariement, placement, affinage, projections, fusion. |
| `src/stacker/` | Empilement d'étoiles. |
| `src/finish.rs` | Post-traitement : géométrie, étirements (MTF, arcsinh, GHS), balance des blancs, lumière, courbes, couleur, détail. |
| `src/gui/` | La fenêtre : les quatre onglets, les boîtes de dialogue, le manuel intégré et les textes de la fenêtre en six langues (`i18n_*.rs`). |
| `src/cli.rs` | La ligne de commande (`panocli`). |
| `src/bin/` | Les programmes : `panostitch` (la fenêtre), `panocli` et `panostack`. |
| `tests/` | Tests : empilement sur des scènes nocturnes synthétiques, assemblage, post-traitement, formats de fichier, les onglets de la fenêtre (aussi cliqués comme le ferait un utilisateur) et la ligne de commande. Lancez-les avec `cargo test --release`. |
| `examples/scripted.rs` | Utiliser l'assemblage depuis votre propre code Rust. |

---

## 17. Questions fréquentes

**Est-ce gratuit ? Envoie-t-il mes photos quelque part ?**
C'est gratuit et open source (GNU GPL 3 ou ultérieure) : sans compte, sans publicité, sans abonnement. Il ne se connecte jamais à Internet ; vos photos restent sur votre ordinateur.

**Windows ou macOS affiche un avertissement au lancement.**
Les téléchargements ne sont pas encore signés (les certificats de signature coûtent de l'argent). L'avertissement concerne la signature absente, pas quelque chose trouvé dans le programme. Comment le lancer quand même : [Lancer le programme](#12-lancer-le-programme).

**Où est l'onglet Empilement d'étoiles (ou l'astrométrie, le FITS) ?**
En mode **☀ Jour**, les outils pour le ciel nocturne sont masqués. Cliquez sur **★ Nuit** en haut à droite. Masquer ne change aucun réglage.

**Mon résultat est noir, gris ou terne.**
Les photos de nuit et les images astronomiques sont *linéaires* : la lumière telle que mesurée, qui paraît sombre tant qu'elle n'est pas étirée. Cliquez sur **Étirement automatique** (dans l'onglet Panorama, aussi **Exposition automatique**). Un fichier enregistré en **Linéaire (pour traitement)** (FITS, XISF, TIFF) paraît sombre dans les visionneuses ordinaires ; c'est normal, il est destiné à la suite du traitement. Pour une image à regarder, enregistrez en **Étirée (pour la visualisation)**, ou en JPEG / PNG. **Vue** → **Tel qu'enregistré** montre ce que contiendra le fichier ; voir [Enregistrer](#13-enregistrer).

**Certaines photos restent `NON RELIÉE`.**
Vérifiez que chacune recouvre vraiment une voisine (d'un tiers ou plus). Photos prises à main levée ou au téléphone : choisissez le préréglage **à main levée / téléphone / intérieur** puis à nouveau **Apparier**. Les images ne montrant que le ciel demandent les fichiers RAW et **toutes les paires** : elles sont alors appariées par leurs étoiles. Le sol proche de l'appareil se décale entre les prises (parallaxe) et peut ne pas s'apparier du tout. Plus dans [Dépannage](#14-dépannage) ; en dernier recours, activez **montrer les images non reliées** et placez-les avec **Ctrl+glisser**.

**Mon empilement montre de petits traits ou points colorés.**
Les pixels chauds du capteur : aligner les images sur les étoiles étire chacun en un petit trait rouge, vert ou bleu. Le mieux : prendre des darks (même pose, ISO et température, bouchon sur l'objectif) et les ajouter. Sans darks, **Retirer les pixels chauds** (Empilement d'étoiles, sous les images de lumière) les retire.

**C'est lent, ou la mémoire manque.**
Activez **RAW en demi-taille** avant le chargement (Panorama : **Avancé** dans la colonne de gauche ; Empilement d'étoiles : **Demi-taille**) : 4× plus rapide, un quart de la mémoire. Dans l'onglet Panorama, les RAW sont relus en pleine taille pour l'enregistrement. Quand l'enregistrement demande plus de mémoire que libre, le message indique quelle **Taille de sortie** convient.

**Les RAW de mon appareil ne sont pas lus, ou sortent tournés.**
Essayez un autre convertisseur dans **RAW via** ; pour un appareil que le décodeur intégré ne connaît pas, installez LibRaw et choisissez **libraw**. Photos mal tournées (prises vers le zénith, balises d'orientation mélangées) : **Ignorer l'orientation EXIF**. Voir [Fichiers RAW](#11-fichiers-raw).

**Dans quel format enregistrer ?**
Pour partager ou imprimer : JPEG (léger) ou TIFF 16 bits (meilleure qualité). Pour continuer le traitement dans l'onglet Post-traitement, Siril ou PixInsight : FITS ou XISF, **Linéaire (pour traitement)**. Voir [Enregistrer](#13-enregistrer).

**Peut-on l'utiliser sans la fenêtre ?**
Oui : `panocli` fait depuis un terminal ce que font les onglets (`panocli --help`), et `panocli run` relance un projet enregistré dans la fenêtre, par exemple sur d'autres photos. Voir [Utilisation sans la fenêtre](#15-utilisation-sans-la-fenêtre).

**Quelque chose ne marche pas, ou vous avez une idée ?**
Signalez-le sur la [page des tickets (issues)](https://github.com/AstroGibbon363/panostitch/issues) : ce que vous avez fait, ce qui s'est passé, la version de PanoStitch et votre système. Les captures d'écran aident ; si le programme s'est fermé, joignez `crash.log` (voir [Dépannage](#14-dépannage)). Un compte GitHub gratuit est nécessaire.
