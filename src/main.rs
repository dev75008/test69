//! Horizons — générateur du site vitrine de paysages.
//!
//! `cargo run` lit les données des paysages ci-dessous et régénère
//! `index.html` (HTML + CSS + JavaScript embarqués, aucune dépendance).
//! Le fichier généré est ensuite publié tel quel sur GitHub Pages.
//! Aucune actualité, aucun flux RSS : uniquement des paysages.

use std::fs;
use std::io;

/// Un paysage de la galerie.
struct Paysage {
    titre: &'static str,
    lieu: &'static str,
    categorie: &'static str,
    description: &'static str,
    /// URL publique stable (images.unsplash.com, vérifiée : HTTP 200, image/jpeg).
    image: &'static str,
}

/// Mélange de paysages spectaculaires, en haute résolution et belle lumière.
const PAYSAGES: &[Paysage] = &[
    Paysage {
        titre: "Le Sommet doré",
        lieu: "Alpes, Suisse",
        categorie: "Montagne",
        description: "Un pic rocheux baigné de lumière dorée au lever du jour, au-dessus d'une mer de nuages.",
        image: "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "Le Lac miroir",
        lieu: "Banff, Canada",
        categorie: "Lac",
        description: "Au coucher du soleil, le lac reflète les montagnes comme un miroir parfait.",
        image: "https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "La Forêt de lumière",
        lieu: "Forêt tempérée",
        categorie: "Forêt",
        description: "Des rayons de soleil percent la canopée et dessinent des colonnes de lumière entre les troncs.",
        image: "https://images.unsplash.com/photo-1441974231531-c6227db76b6e?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "La Plage turquoise",
        lieu: "Mer des Caraïbes",
        categorie: "Mer",
        description: "Sable blanc, eau turquoise et lumière éclatante : la mer dans toute sa pureté.",
        image: "https://images.unsplash.com/photo-1507525428034-b723cf961d3e?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "Les Dunes du désert",
        lieu: "Sahara",
        categorie: "Désert",
        description: "Des dunes sculptées par le vent, sous une lumière chaude qui embrase le sable.",
        image: "https://images.unsplash.com/photo-1473580044384-7ba9967e16a0?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "L'Aurore boréale",
        lieu: "Laponie",
        categorie: "Aurore",
        description: "Des voiles verts et violets dansent dans le ciel nocturne au-dessus des terres gelées.",
        image: "https://images.unsplash.com/photo-1531366936337-7c912a4589a7?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "La Cascade",
        lieu: "Vallée verdoyante",
        categorie: "Cascade",
        description: "L'eau se jette dans un écrin de verdure, dans un souffle de fraîcheur et de brume.",
        image: "https://images.unsplash.com/photo-1432405972618-c60b0225b8f9?w=1600&q=80&auto=format&fit=crop",
    },
    Paysage {
        titre: "La Brume du matin",
        lieu: "Montagnes brumeuses",
        categorie: "Montagne",
        description: "Au petit matin, la brume s'accroche aux vallées et adoucit les sommets d'une lumière d'or.",
        image: "https://images.unsplash.com/photo-1470071459604-3b5ec3a7fe05?w=1600&q=80&auto=format&fit=crop",
    },
];

/// Image du hero plein écran (haute résolution, lumière dorée).
const HERO_IMAGE: &str =
    "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=2400&q=85&auto=format&fit=crop";

const CSS: &str = r##"
:root {
  --fond: #0b0e13;
  --fond-doux: #12161f;
  --carte: #161b26;
  --texte: #f4efe6;
  --texte-doux: #b9b3a6;
  --or: #d9a441;
  --or-clair: #f0c268;
  --ligne: rgba(244, 239, 230, 0.14);
}
* { margin: 0; padding: 0; box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  background: var(--fond);
  color: var(--texte);
  font-family: "Manrope", system-ui, -apple-system, "Segoe UI", sans-serif;
  line-height: 1.6;
}
img { display: block; max-width: 100%; }
a { color: inherit; }

/* ---------- Hero plein écran ---------- */
.hero {
  min-height: 100svh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  text-align: center;
  padding: 6rem 1.5rem 4rem;
  position: relative;
  background: linear-gradient(180deg, rgba(11,14,19,0.25) 0%, rgba(11,14,19,0.55) 65%, var(--fond) 100%), url("HERO_URL") center/cover no-repeat;
}
.hero::after {
  content: "";
  position: absolute;
  inset: 0;
  background: radial-gradient(ellipse at center, transparent 45%, rgba(11,14,19,0.45) 100%);
  pointer-events: none;
}
.hero > * { position: relative; z-index: 1; }
.sur-titre {
  letter-spacing: 0.45em;
  text-transform: uppercase;
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--or-clair);
  margin-bottom: 1.4rem;
}
.hero h1 {
  font-family: "Cormorant Garamond", Georgia, serif;
  font-weight: 500;
  font-size: clamp(3.2rem, 9vw, 7rem);
  line-height: 1.02;
  letter-spacing: 0.01em;
}
.hero h1 em { font-style: italic; color: var(--or-clair); }
.hero p {
  max-width: 34rem;
  margin: 1.6rem auto 2.4rem;
  color: #e8e2d4;
  font-size: clamp(1rem, 2vw, 1.2rem);
}
.bouton {
  display: inline-block;
  padding: 0.95rem 2.2rem;
  border: 1px solid var(--or);
  border-radius: 999px;
  color: #fff;
  text-decoration: none;
  font-weight: 600;
  letter-spacing: 0.06em;
  background: rgba(217, 164, 65, 0.16);
  backdrop-filter: blur(6px);
  transition: background 0.25s, transform 0.25s;
}
.bouton:hover { background: rgba(217, 164, 65, 0.38); transform: translateY(-2px); }
.defiler {
  position: absolute;
  bottom: 1.6rem;
  left: 50%;
  transform: translateX(-50%);
  font-size: 0.75rem;
  letter-spacing: 0.35em;
  text-transform: uppercase;
  color: var(--texte-doux);
  text-decoration: none;
}

/* ---------- Sections ---------- */
section { padding: 5.5rem 1.5rem; max-width: 1200px; margin: 0 auto; }
.titre-section {
  font-family: "Cormorant Garamond", Georgia, serif;
  font-weight: 500;
  font-size: clamp(2rem, 5vw, 3.2rem);
  line-height: 1.1;
  margin-bottom: 0.8rem;
}
.titre-section em { font-style: italic; color: var(--or-clair); }
.sous-titre { color: var(--texte-doux); max-width: 38rem; margin-bottom: 2.5rem; }

/* ---------- Filtres ---------- */
.filtres { display: flex; flex-wrap: wrap; gap: 0.6rem; margin-bottom: 2.2rem; }
.filtre {
  padding: 0.55rem 1.2rem;
  border-radius: 999px;
  border: 1px solid var(--ligne);
  background: transparent;
  color: var(--texte-doux);
  font: inherit;
  font-size: 0.9rem;
  cursor: pointer;
  transition: all 0.2s;
}
.filtre:hover { border-color: var(--or); color: var(--texte); }
.filtre.actif { background: var(--or); border-color: var(--or); color: #14100a; font-weight: 700; }

/* ---------- Galerie ---------- */
.galerie {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 1.6rem;
}
.carte {
  background: var(--carte);
  border: 1px solid var(--ligne);
  border-radius: 20px;
  overflow: hidden;
  transition: transform 0.35s ease, border-color 0.35s ease, box-shadow 0.35s ease;
}
.carte:hover {
  transform: translateY(-6px);
  border-color: rgba(217, 164, 65, 0.55);
  box-shadow: 0 24px 50px rgba(0, 0, 0, 0.45);
}
.carte img {
  width: 100%;
  height: 260px;
  object-fit: cover;
  transition: transform 0.6s ease;
}
.carte:hover img { transform: scale(1.05); }
.carte .corps { padding: 1.4rem 1.5rem 1.6rem; }
.etiquette {
  display: inline-block;
  font-size: 0.72rem;
  letter-spacing: 0.25em;
  text-transform: uppercase;
  color: var(--or-clair);
  margin-bottom: 0.5rem;
}
.carte h3 {
  font-family: "Cormorant Garamond", Georgia, serif;
  font-size: 1.6rem;
  font-weight: 600;
  line-height: 1.15;
}
.carte .lieu { color: var(--texte-doux); font-size: 0.92rem; margin: 0.25rem 0 0.7rem; }
.carte p { color: #d8d2c4; font-size: 0.96rem; }
.carte.masquee { display: none; }

/* ---------- Citation ---------- */
.citation { text-align: center; background: var(--fond-doux); border-top: 1px solid var(--ligne); border-bottom: 1px solid var(--ligne); }
.citation blockquote {
  font-family: "Cormorant Garamond", Georgia, serif;
  font-style: italic;
  font-size: clamp(1.5rem, 3.5vw, 2.3rem);
  line-height: 1.35;
  max-width: 46rem;
  margin: 0 auto;
}
.citation cite { display: block; margin-top: 1.2rem; font-style: normal; color: var(--texte-doux); letter-spacing: 0.2em; text-transform: uppercase; font-size: 0.8rem; }

/* ---------- Pied de page ---------- */
footer { padding: 3rem 1.5rem 6rem; text-align: center; color: var(--texte-doux); font-size: 0.9rem; }
footer a { color: var(--or-clair); }

/* ---------- Son du vent ---------- */
.bouton-vent {
  position: fixed;
  right: 1.2rem;
  bottom: 1.2rem;
  z-index: 50;
  display: flex;
  align-items: center;
  gap: 0.55rem;
  padding: 0.8rem 1.3rem;
  border-radius: 999px;
  border: 1px solid rgba(217, 164, 65, 0.7);
  background: rgba(11, 14, 19, 0.85);
  color: var(--texte);
  font: inherit;
  font-size: 0.92rem;
  font-weight: 600;
  cursor: pointer;
  backdrop-filter: blur(8px);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
  transition: background 0.25s, transform 0.25s;
}
.bouton-vent:hover { background: rgba(217, 164, 65, 0.3); transform: translateY(-2px); }
.bouton-vent .icone { font-size: 1.15rem; }
.bouton-vent.actif { background: var(--or); color: #14100a; border-color: var(--or); }
.toast {
  position: fixed;
  left: 50%;
  bottom: 5.5rem;
  transform: translateX(-50%) translateY(20px);
  background: rgba(11, 14, 19, 0.92);
  border: 1px solid rgba(217, 164, 65, 0.6);
  color: var(--texte);
  padding: 0.7rem 1.3rem;
  border-radius: 999px;
  font-size: 0.9rem;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.3s, transform 0.3s;
  z-index: 50;
  white-space: nowrap;
}
.toast.visible { opacity: 1; transform: translateX(-50%) translateY(0); }

@media (max-width: 640px) {
  section { padding: 3.5rem 1.1rem; }
  .carte img { height: 220px; }
  .bouton-vent { right: 0.8rem; bottom: 0.8rem; padding: 0.7rem 1rem; font-size: 0.85rem; }
}
"##;

/// JavaScript embarqué : filtres de la galerie + son de vent du désert
/// (Web Audio API, bruit filtré généré localement, sans fichier audio externe).
///
/// Le son ne peut pas démarrer tout seul : les navigateurs bloquent la lecture
/// audio automatique sans interaction. Il démarre donc :
///   1. quand on clique sur le bouton « Activer le son du vent » ;
///   2. ou dès la première interaction avec la page (clic / touche),
///      sauf si l'utilisateur a déjà coupé le son.
const JS: &str = r##"
(function () {
  // ---------- Filtres de la galerie ----------
  var boutons = document.querySelectorAll(".filtre");
  boutons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      boutons.forEach(function (b) { b.classList.remove("actif"); });
      btn.classList.add("actif");
      var cat = btn.dataset.categorie;
      document.querySelectorAll(".carte").forEach(function (carte) {
        carte.classList.toggle("masquee", cat !== "Toutes" && carte.dataset.categorie !== cat);
      });
    });
  });

  // ---------- Son de vent du désert (Web Audio API) ----------
  var bouton = document.getElementById("bouton-vent");
  var libelle = document.getElementById("libelle-vent");
  var toast = document.getElementById("toast-vent");
  var contexte = null, gainPrincipal = null, enMarche = false, refuse = false, toastTimer = null;

  function afficherToast(message) {
    toast.textContent = message;
    toast.classList.add("visible");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { toast.classList.remove("visible"); }, 3200);
  }

  function creerVent() {
    contexte = new (window.AudioContext || window.webkitAudioContext)();
    // Bruit blanc en boucle (4 secondes), source de tout le son.
    var duree = 4 * contexte.sampleRate;
    var tampon = contexte.createBuffer(1, duree, contexte.sampleRate);
    var donnees = tampon.getChannelData(0);
    for (var i = 0; i < duree; i++) { donnees[i] = Math.random() * 2 - 1; }
    var source = contexte.createBufferSource();
    source.buffer = tampon;
    source.loop = true;

    // Filtre passe-bas : le vent est un bruit grave et doux.
    var filtre = contexte.createBiquadFilter();
    filtre.type = "lowpass";
    filtre.frequency.value = 420;
    filtre.Q.value = 0.6;

    // LFO lent sur la fréquence du filtre : le vent monte et redescend.
    var lfo = contexte.createOscillator();
    lfo.frequency.value = 0.07;
    var lfoGain = contexte.createGain();
    lfoGain.gain.value = 220;
    lfo.connect(lfoGain);
    lfoGain.connect(filtre.frequency);
    lfo.start();

    // Rafales : LFO très lent sur le volume.
    var rafale = contexte.createOscillator();
    rafale.frequency.value = 0.11;
    var rafaleGain = contexte.createGain();
    rafaleGain.gain.value = 0.05;
    var volumeBase = contexte.createGain();
    volumeBase.gain.value = 0.10; // volume doux
    rafale.connect(rafaleGain);
    rafaleGain.connect(volumeBase.gain);
    rafale.start();

    gainPrincipal = contexte.createGain();
    gainPrincipal.gain.value = 0;
    source.connect(filtre);
    filtre.connect(volumeBase);
    volumeBase.connect(gainPrincipal);
    gainPrincipal.connect(contexte.destination);
    source.start();
  }

  function demarrerVent() {
    if (enMarche || refuse) return;
    try {
      if (!contexte) creerVent();
      if (contexte.state === "suspended") { contexte.resume(); }
      gainPrincipal.gain.linearRampToValueAtTime(1, contexte.currentTime + 2.5);
      enMarche = true;
      bouton.classList.add("actif");
      libelle.textContent = "Couper le son du vent";
      afficherToast("Son du vent du désert activé");
    } catch (e) { /* Audio indisponible sur ce navigateur : on reste silencieux. */ }
  }

  function arreterVent() {
    if (!enMarche) return;
    gainPrincipal.gain.linearRampToValueAtTime(0, contexte.currentTime + 1.2);
    enMarche = false;
    bouton.classList.remove("actif");
    libelle.textContent = "Activer le son du vent";
    afficherToast("Son du vent coupé");
  }

  bouton.addEventListener("click", function () {
    if (enMarche) { refuse = true; arreterVent(); }
    else { refuse = false; demarrerVent(); }
  });

  // Première interaction avec la page : on tente de lancer le vent,
  // les navigateurs l'autorisent à ce moment-là.
  function premiereInteraction() {
    demarrerVent();
    window.removeEventListener("pointerdown", premiereInteraction);
    window.removeEventListener("keydown", premiereInteraction);
  }
  window.addEventListener("pointerdown", premiereInteraction);
  window.addEventListener("keydown", premiereInteraction);
})();
"##;

/// Génère une carte de paysage.
fn carte(p: &Paysage) -> String {
    format!(
        "<article class=\"carte\" data-categorie=\"{categorie}\">\n\
         <img src=\"{image}\" alt=\"{titre} — {lieu}\" loading=\"lazy\">\n\
         <div class=\"corps\">\n\
         <span class=\"etiquette\">{categorie}</span>\n\
         <h3>{titre}</h3>\n\
         <p class=\"lieu\">{lieu}</p>\n\
         <p>{description}</p>\n\
         </div>\n</article>\n",
        categorie = p.categorie,
        image = p.image,
        titre = p.titre,
        lieu = p.lieu,
        description = p.description,
    )
}

fn generer_html() -> String {
    let mut cartes = String::new();
    for p in PAYSAGES {
        cartes.push_str(&carte(p));
    }

    let mut categories = vec!["Toutes"];
    for p in PAYSAGES {
        if !categories.contains(&p.categorie) {
            categories.push(p.categorie);
        }
    }
    let mut filtres = String::new();
    for (i, c) in categories.iter().enumerate() {
        filtres.push_str(&format!(
            "<button class=\"filtre{}\" data-categorie=\"{c}\">{c}</button>\n",
            if i == 0 { " actif" } else { "" },
            c = c
        ));
    }

    let css = CSS.replace("HERO_URL", HERO_IMAGE);

    format!(
        r##"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Horizons — Paysages d'exception</title>
<meta name="description" content="Horizons, une galerie de paysages spectaculaires : montagnes, mer, forêt, lac, désert, aurore boréale. Site généré en Rust.">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:ital,wght@0,500;0,600;1,500&family=Manrope:wght@400;600;700&display=swap" rel="stylesheet">
<style>{css}</style>
</head>
<body>

<header class="hero">
  <p class="sur-titre">Galerie de paysages</p>
  <h1>Horizons<br><em>d'exception</em></h1>
  <p>Des montagnes dorées aux dunes du désert, des forêts de lumière aux aurores boréales : huit paysages spectaculaires, réunis dans une seule page.</p>
  <a class="bouton" href="#galerie">Explorer la galerie</a>
  <a class="defiler" href="#galerie">Défiler ↓</a>
</header>

<main>
  <section id="galerie">
    <h2 class="titre-section">La galerie, <em>en pleine lumière</em></h2>
    <p class="sous-titre">Chaque photographie est choisie pour sa lumière : lever de soleil, heure dorée, ciel d'orage ou nuit polaire. Filtrez par ambiance et laissez-vous porter.</p>
    <div class="filtres">
{filtres}    </div>
    <div class="galerie">
{cartes}    </div>
  </section>

  <section class="citation">
    <blockquote>« La nature ne se presse pas, et pourtant tout s'y accomplit. »</blockquote>
    <cite>— Lao Tseu</cite>
  </section>
</main>

<footer>
  <p>Horizons — site vitrine généré en Rust (<code>cargo run</code> régénère cette page).</p>
  <p>Photographies : <a href="https://unsplash.com" target="_blank" rel="noopener">Unsplash</a> — libres d'utilisation.</p>
</footer>

<button id="bouton-vent" class="bouton-vent" type="button" aria-pressed="false">
  <span class="icone">🌬️</span><span id="libelle-vent">Activer le son du vent</span>
</button>
<div id="toast-vent" class="toast" role="status"></div>

<script>{js}</script>
</body>
</html>
"##,
        css = css,
        filtres = filtres,
        cartes = cartes,
        js = JS,
    )
}

fn main() -> io::Result<()> {
    let html = generer_html();
    fs::write("index.html", &html)?;
    println!(
        "index.html généré : {} paysages, {} octets.",
        PAYSAGES.len(),
        html.len()
    );
    Ok(())
}
