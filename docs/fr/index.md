---
title: ARGVUS Viewer
description: Affiche les images et les documents PDF, un dossier à la fois, avec zoom, rotation, vignettes, recherche, diaporama, impression et clavier.
---

# ARGVUS Viewer

ARGVUS Viewer ouvre des images et des documents PDF. Il affiche les autres images et documents du même dossier, pour les parcourir au clavier ou à la souris. Il fonctionne uniquement sur votre ordinateur. Il n’a pas d’accès au réseau et n’envoie aucune télémétrie.

ARGVUS Viewer fonctionne sans le bureau ARGVUS. Avec le paquet `argvus`, il utilise le thème et la langue d’ARGVUS, et `argvus viewer` lance la même commande avec les mêmes arguments.

```bash
argvus-viewer                     # page d’accueil avec les boutons d’ouverture
argvus-viewer photo.jpg           # une image, avec les autres images du dossier
argvus-viewer rapport.pdf         # un document PDF
argvus-viewer ~/Images            # un dossier, à partir de son premier fichier
```

## Ouvrir des fichiers

Indiquez un fichier, un dossier ou plusieurs fichiers sur la ligne de commande, déposez-les sur la fenêtre, ou utilisez la barre d’outils, **Ctrl+O** (fichiers) ou **Ctrl+Maj+O** (dossier).

- Un fichier s’ouvre avec les autres fichiers pris en charge de son dossier, dans l’ordre des noms. Les sous-dossiers et les fichiers cachés ne sont pas listés.
- Un dossier s’ouvre sur son premier fichier.
- Plusieurs fichiers n’affichent que ces fichiers, dans l’ordre donné.
- Chaque lancement ouvre sa propre fenêtre, dont le titre est le nom du fichier.
- La liste suit le dossier. Les fichiers ajoutés, supprimés ou renommés apparaissent d’eux-mêmes.
- Dans un dossier, les fichiers sont reconnus à leur extension. Un fichier que vous indiquez est aussi reconnu comme PDF à son contenu.

Formats pris en charge : PNG, JPEG, WebP, GIF (y compris animé), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC et HEIF (ceux-ci nécessitent `libheif`), et PDF. Les autres images que GdkPixbuf sait décoder s’ouvrent lorsque vous les indiquez directement.

## Passer d’un fichier ou d’une page à l’autre

- **Droite** et **Gauche** (ou **L** et **H**) déplacent une image ou une page plus grande que la fenêtre. Quand elle tient, elles passent à la page suivante ou précédente, ou au fichier suivant ou précédent quand il n’y a qu’une page.
- **Bas** et **Haut** font défiler une image ou une page plus grande.
- **N** et **P** vont au fichier suivant et précédent. **Page Down** et **Page Up** vont à la page suivante et précédente.
- **Espace** fait défiler le reste de la page, puis passe à la page ou au fichier suivant. **Retour arrière** revient en arrière.
- **Début** et **Fin** vont à la première et à la dernière page ou au premier et au dernier fichier.
- **G** (ou **Ctrl+G**) demande un numéro : une page de PDF, ou un fichier du dossier.

## Zoom et rotation

- **+** et **-** zooment et dézooment par paliers. **0** ajuste l’image à la fenêtre, **W** ajuste la largeur, et **1** affiche la taille réelle.
- Les dessins (SVG) et les pages PDF sont redessinés à chaque zoom, et restent nets.
- **R** pivote à droite, et **Maj+R** pivote à gauche. **M** et **Maj+M** font un miroir horizontal ou vertical.
- Les photos sont orientées selon leur orientation EXIF à l’ouverture.
- La rotation et le miroir ne modifient que l’affichage. La visionneuse ne modifie jamais un fichier.

## Vignettes et informations

- **T** affiche ou masque la bande de petites images. Elle montre les fichiers du dossier, ou les pages quand un PDF de plusieurs pages est ouvert.
- **I** affiche le panneau d’informations : nom, dossier, type, titre, auteur, pages ou dimensions, taille et date de modification. Le titre et l’auteur n’apparaissent que pour les documents PDF.

## Diaporama et plein écran

- **S** (ou **F5**) lance un diaporama en plein écran. Chaque fichier ou page reste affiché 5 secondes par défaut. **[** accélère le diaporama et **]** le ralentit, de 1 à 60 secondes.
- Pendant le diaporama, l’écran ne se met pas en veille. Un PDF protégé par mot de passe est ignoré.
- **F** (ou **F11**) bascule le plein écran. En plein écran, la barre d’outils apparaît pendant que le pointeur bouge.
- **A** met en pause ou relance une image animée.

## Documents PDF

- Un PDF affiche une page à la fois. **Page Down** et **Page Up** changent de page, et la molette fait défiler la page.
- **Ctrl+F** (ou **/**) recherche un texte dans le document. **Entrée** va à la correspondance suivante et **Maj+Entrée** à la précédente. Les correspondances sont surlignées.
- Un PDF protégé par mot de passe demande ce mot de passe. Il n’est conservé qu’en mémoire pendant que le document est ouvert.
- **Ctrl+C** copie le texte de la page.

## Copier, imprimer et corbeille

- **Ctrl+C** copie l’image, ou le texte de la page d’un PDF.
- **Ctrl+Maj+C** copie le chemin du fichier.
- **Ctrl+P** ouvre la boîte d’impression du système. Les images sont ajustées à la feuille, tournées comme à l’écran. Pour un PDF, la boîte démarre sur la page affichée. L’impression nécessite CUPS.
- **E** ouvre le fichier dans une autre application, que vous choisissez.
- **Suppr** déplace le fichier dans la corbeille du bureau. La visionneuse demande d’abord confirmation, et **Annuler** est sélectionné.

## Clavier

La première touche de chaque ligne figure sur la page des raccourcis. Les autres touches fonctionnent aussi. Ctrl+Q et Q ferment la fenêtre.

| Touche | Aussi | Action |
|---|---|---|
| → | L | Suivant, ou aller à droite |
| ← | H | Précédent, ou aller à gauche |
| ↓ | J | Descendre |
| ↑ | K | Monter |
| N | | Fichier suivant |
| P | | Fichier précédent |
| Page Down | | Page suivante |
| Page Up | | Page précédente |
| Space | | Continuer |
| Backspace | Shift+Space | Revenir |
| Home | | Première page ou premier fichier |
| End | | Dernière page ou dernier fichier |
| G | Ctrl+G | Aller à une page ou un fichier |
| Ctrl+F | / | Rechercher dans le document |
| + | =, Ctrl++, Ctrl+= | Zoom avant |
| - | Ctrl+- | Zoom arrière |
| 0 | Ctrl+0 | Ajuster à la fenêtre |
| 1 | | Taille réelle |
| W | | Ajuster à la largeur |
| R | | Pivoter à droite |
| Shift+R | | Pivoter à gauche |
| M | | Miroir horizontal |
| Shift+M | | Miroir vertical |
| F | F11 | Plein écran |
| S | F5 | Diaporama |
| [ | | Diaporama plus rapide |
| ] | | Diaporama plus lent |
| A | | Suspendre ou lire l’animation |
| T | | Vignettes |
| I | | Informations |
| O | | Trier par nom ou plus récents |
| Ctrl+O | | Ouvrir des fichiers |
| Ctrl+Shift+O | | Ouvrir un dossier |
| E | | Ouvrir avec une autre application |
| Ctrl+R | | Relire |
| Ctrl+C | | Copier l’image ou le texte de la page |
| Ctrl+Shift+C | | Copier le chemin |
| Ctrl+P | | Imprimer |
| Delete | | Mettre à la corbeille |
| ? | F1 | Raccourcis |
| Q | Ctrl+Q | Fermer |

**Échap** quitte ce qui est ouvert en dernier : la page des raccourcis, une question, le diaporama ou le plein écran. Elle ne ferme pas la fenêtre.

## Souris

| Action | Effet |
|---|---|
| Molette | Zoome une image. Fait défiler un PDF. |
| Ctrl+molette | Zoome |
| Défilement au pavé tactile | Déplace une image ou une page |
| Pincement (pavé tactile) | Zoome |
| Glisser | Déplace une image ou une page |
| Double clic | Plein écran |
| Boutons latéraux | Fichier précédent et suivant |
| Clic sur une vignette | Ouvre ce fichier ou cette page |
| Déposer des fichiers ou un dossier | Les ouvre |

## Réglages

La fenêtre enregistre ses préférences dans `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (par défaut `~/.config/argvus/viewer/config.toml`) quand vous les modifiez.

| Réglage | Clé | Valeurs | Par défaut | Modifié avec |
|---|---|---|---|---|
| Vignettes | `thumbnails` | `true`, `false` | `true` | T |
| Tri | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Durée du diaporama | `slideshow_seconds` | 1 à 60 | `5` | [ et ] |

Un fichier non valide est ignoré, et les valeurs par défaut sont utilisées.

## Ligne de commande

```text
argvus-viewer [CHEMIN]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMÉRO]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `CHEMIN` est un fichier ou un dossier. Les adresses `file://` d’un gestionnaire de fichiers sont acceptées.
- `-f` ouvre en plein écran. `-s` lance un diaporama en plein écran.
- `-p NUMÉRO` ouvre un document à cette page. Les pages sont numérotées à partir de 1.
- `--completions SHELL` affiche le script de complétion de `bash`, `elvish`, `fish`, `powershell` ou `zsh`.

## Application par défaut

Sur le bureau ARGVUS, ARGVUS Viewer est la visionneuse d’images et de PDF par défaut. Les applications par défaut enregistrées auparavant sont conservées. Pour le choisir, ouvrez ARGVUS Control Center, allez dans **Préférences > Applications par défaut** et choisissez **ARGVUS Viewer** pour **Visionneuse d'images** et pour **Visionneuse PDF**. Hors d’ARGVUS, l’installation du paquet ne modifie pas les applications par défaut.

## Dépannage

- **Les fichiers AVIF, HEIC ou HEIF ne s’ouvrent pas.** Installez `libheif`. Sans lui, la fenêtre indique que le fichier n’a pas pu être ouvert et donne la raison fournie par le chargeur.
- **L’impression ne fonctionne pas.** Installez `cups`. Les imprimantes s’ajoutent dans ARGVUS Control Center, sous **Matériel et connectivité > Imprimantes**.
- **Une image est tournée dans le mauvais sens.** La visionneuse suit l’orientation enregistrée dans la photo. Utilisez **R** ou **Maj+R** pour la tourner à l’écran ; le fichier n’est pas modifié.
