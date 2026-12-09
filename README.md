# Horizons — Paysages d'exception

Site vitrine de paysages spectaculaires : montagnes, mer, forêt, lac, désert,
aurore boréale, cascade… Un mélange de paysages en haute résolution et en
belle lumière (lever de soleil, heure dorée), avec un design premium :
hero plein écran, grandes images, typographie élégante.

**Site en ligne (GitHub Pages) :** https://dev75008.github.io/test69/

## Le site est généré en Rust

Le programme Rust (`src/main.rs`) contient les données des paysages
(titre, lieu, catégorie, description, image) et génère le fichier
`index.html` statique (HTML + CSS + JavaScript embarqués).

Aucune actualité, aucun flux RSS : uniquement des paysages.

## Lancer le site

```bash
cargo run
```

Cette commande régénère `index.html` à la racine du dépôt.
Ouvrez ensuite `index.html` dans un navigateur, ou publiez-le via
GitHub Pages (le dépôt est déjà configuré pour cela).

## Le son du vent du désert

Le site propose un son de vent du désert en arrière-plan, en boucle :
il est généré localement avec la Web Audio API (bruit filtré, sans
fichier audio externe), avec un volume doux.

Les navigateurs bloquent la lecture audio automatique sans interaction :
le son ne démarre donc pas tout seul à l'arrivée sur la page. Il se
lance dès la première interaction (clic ou touche du clavier), ou en
cliquant sur le bouton bien visible **« Activer le son du vent »**
en bas à droite. Le même bouton permet de le couper à tout moment.

## Stack

- Rust (édition 2021, aucune dépendance) — génération du site
- HTML / CSS / JavaScript purs — page statique
- Polices Google Fonts (Cormorant Garamond, Manrope)
- Photographies : [Unsplash](https://unsplash.com) (libres d'utilisation)
