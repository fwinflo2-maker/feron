import energie from "@/images/atlas/energie.webp";
import festival from "@/images/atlas/festival.webp";
import lampes from "@/images/atlas/lampes.webp";
import orbites from "@/images/atlas/orbites.webp";
import quartier from "@/images/atlas/quartier.webp";
import radio from "@/images/atlas/radio.webp";
import traversees from "@/images/atlas/traversees.webp";

const PAGES = { energie, festival, lampes, orbites, quartier, radio, traversees };

/** Dépôt d'Atlas. */
export const DEPOT_ATLAS = "https://github.com/fwinflo2-maker/atlas";

const site = (id: keyof typeof PAGES, nom: string, genre: string, texte: string, alt: string, fond: string, encre: string) => ({
  id,
  nom,
  genre,
  texte,
  alt,
  fond,
  encre,
  /** Le site entier, de haut en bas. */
  page: PAGES[id],
  source: `${DEPOT_ATLAS}/tree/main/exemples/${id}`,
});

/** Trois sites en 3D. Leurs scènes tournent aussi dans nos pages : public/atlas/scenes.
 * Les images sont les captures d'Atlas (.github/captures), prises par son vrai moteur. */
export const EN_RELIEF = [
  site("radio", "Onde", "Un produit en 3D", "La radio change de couleur, puis se démonte pièce par pièce.", "Onde : une radio corail en 3D devant son nom écrit en très grand, avec quatre couleurs au choix.", "#ffc2a6", "#4a0f05"),
  site("quartier", "Les Filaos", "Une maquette à visiter", "Quatre immeubles, une lagune, et la lumière de chaque heure du jour.", "Les Filaos : la maquette 3D d'un quartier au coucher du soleil, avec ses immeubles, ses arbres et sa lagune.", "#f3a27e", "#3a1424"),
  site("orbites", "Huit voisines", "Le ciel en 3D", "Le Soleil et ses planètes, puis chacune de près avec ses vraies mesures.", "Huit voisines : le Soleil et les huit planètes sur leurs orbites, dans un ciel violet.", "#140b3d", "#f2efff"),
];

/** Quatre sites à plat. Comme pour les trois autres, les entreprises sont inventées. */
export const A_PLAT = [
  site("lampes", "Lueur", "Une boutique", "La lampe se redessine à chaque choix. Le serveur relit les prix avant d'accepter la commande.", "Lueur : une lampe rouge allumée sur un fond rose, et ses réglages : abat-jour, couleur, pied.", "#ffd9cc", "#1d1b20"),
  site("traversees", "La Lagunaire", "Une réservation", "On touche une place sur le plan du bateau, et le total suit. Les horaires existent aussi en JSON, pour les programmes.", "La Lagunaire : les départs du jour à gauche, le plan des places d'un bateau à droite.", "#0b5b63", "#ffffff"),
  site("festival", "Grand Bruit", "Un festival", "Trois nuits de concerts à composer. Le site prévient quand deux concerts tombent à la même heure.", "Grand Bruit : le programme de trois nuits de musique, en lettres bleues géantes sur un fond rose.", "#ff7bc8", "#1a12a8"),
  site("energie", "Plein Jour", "Un tableau de bord", "Ce qu'un toit d'école produit et ce que l'école consomme, heure par heure.", "Plein Jour : la courbe jaune de la production solaire d'une journée, et celle de la consommation.", "#e2f0ff", "#3d1550"),
];

export const SITES = [EN_RELIEF[0], EN_RELIEF[1], EN_RELIEF[2], ...A_PLAT];
