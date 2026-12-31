/** Les boutons des scènes montrées sur le site ; l'ordre est celui de public/atlas/scenes. */
type Choix = { nom: string; options: [nom: string, valeur: number][] }[];

const suite = (nom: string, noms: string[]): Choix[number] => ({ nom, options: noms.map((n, i) => [n, i]) });

export const HEURES: Choix = [suite("L'heure", ["7 h", "13 h", "18 h", "21 h"])];
export const RADIO: Choix = [suite("La couleur", ["Corail", "Menthe", "Soleil", "Encre"]), { nom: "La radio", options: [["Montée", 0], ["Démontée", 4]] }];
export const ASTRES: Choix = [suite("La planète", ["Le Soleil", "Mercure", "Vénus", "La Terre", "Mars", "Jupiter", "Saturne", "Uranus", "Neptune"])];
