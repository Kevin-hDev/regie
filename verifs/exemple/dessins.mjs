// Les formes que les scènes partagent, en SVG. Aucune image, aucune photo : tout est dessiné ici.
import { borne, doux, part } from './temps.mjs';

export const LARGEUR = 540;
export const HAUTEUR = 960;
export const C = {
	encre: '#1F3329', creme: '#FFF8EA', blanc: '#FFFFFF', feuille: '#3E8E5A', jeune: '#7DBE67', tige: '#4F8A46', terre: '#5C3D2C', mouillee: '#3A251B',
	pot: '#D0683E', potOmbre: '#B2532E', soleil: '#F7B733', eau: '#3A8DC4', tomate: '#E0463A', radis: '#D8386A', bois: '#A9713F', metal: '#8FA3AD', peau: '#E8B08C',
};

export const groupe = (contenu, { x = 0, y = 0, tour = 0, taille = 1, tailleX = taille, clair = 1 } = {}) =>
	`<g transform="translate(${x} ${y}) rotate(${tour}) scale(${tailleX} ${taille})" opacity="${clair}">${contenu}</g>`;
export const rect = (x, y, l, h, couleur, rayon = 0) => `<rect x="${x}" y="${y}" width="${l}" height="${h}" rx="${rayon}" fill="${couleur}"/>`;
export const rond = (x, y, r, couleur) => `<circle cx="${x}" cy="${y}" r="${Math.max(0, r)}" fill="${couleur}"/>`;
export const trait = (d, couleur, epaisseur, avance = 1) =>
	avance <= 0 ? '' : `<path d="${d}" fill="none" stroke="${couleur}" stroke-width="${epaisseur}" stroke-linecap="round" pathLength="1" stroke-dasharray="${avance} 2"/>`;

/** Part de (x, y) et pointe vers `tour` : 0 vers le haut, 90 vers la droite. */
export const feuille = (x, y, tour, longueur, couleur = C.feuille, large = 0.42) => {
	if (longueur < 1) return '';
	const l = longueur * large;
	const bord = `M0 0C${l} ${-longueur * 0.2} ${l} ${-longueur * 0.7} 0 ${-longueur}C${-l} ${-longueur * 0.7} ${-l} ${-longueur * 0.2} 0 0Z`;
	return groupe(`<path d="${bord}" fill="${couleur}"/><path d="M0 ${-longueur * 0.08}V${-longueur * 0.82}" stroke="#fff" stroke-opacity=".28" stroke-width="${Math.max(1.5, longueur * 0.035)}" stroke-linecap="round"/>`, { x, y, tour });
};

/** (x, y) : le milieu du bord. */
export const pot = (x, y, l, h, { couleur = C.pot, ombre = C.potOmbre, terre = C.terre } = {}) => {
	const bas = l * 0.36;
	return groupe([
		`<ellipse cx="0" cy="4" rx="${l / 2 - 8}" ry="12" fill="${terre}"/>`,
		`<path d="M${-l / 2 + 10} 26L${-bas} ${h - 10}Q${-bas} ${h} ${-bas + 10} ${h}H${bas - 10}Q${bas} ${h} ${bas} ${h - 10}L${l / 2 - 10} 26Z" fill="${couleur}"/>`,
		`<path d="M${l / 2 - 46} 26L${bas - 30} ${h}H${bas - 10}Q${bas} ${h} ${bas} ${h - 10}L${l / 2 - 10} 26Z" fill="${ombre}" opacity=".55"/>`,
		rect(-l / 2, 4, l, 34, couleur, 9),
		rect(-l / 2 + 10, 38, l - 20, 7, ombre, 0),
	].join(''), { x, y });
};

export const soleil = (x, y, r, t, couleur = C.soleil) => {
	const rayons = Array.from({ length: 12 }, (_, i) => groupe(rect(-r * 0.07, -r * 1.62, r * 0.14, r * 0.36, couleur, r * 0.07), { tour: i * 30 })).join('');
	return groupe(groupe(rayons, { tour: t * 12 }) + rond(0, 0, r, couleur), { x, y });
};

export const goutte = (x, y, taille, clair = 1) => groupe(`<path d="M0 -14C9 -2 10 3 10 6A10 10 0 0 1 -10 6C-10 3 -9 -2 0 -14Z" fill="${C.eau}"/>`, { x, y, taille, clair });

/** La pomme est à gauche ; (x, y) : le milieu du corps. */
export const arrosoir = (x, y, tour) => groupe([
	trait('M58 -30C120 -52 118 52 58 38', C.metal, 13),
	`<path d="M-52 18L-132 -52" stroke="${C.metal}" stroke-width="20" stroke-linecap="round"/>`,
	groupe(rect(-9, -30, 18, 60, '#73888F', 7), { x: -138, y: -57, tour: -49 }),
	rect(-62, -52, 124, 108, C.metal, 16),
	rect(-62, -52, 124, 20, '#73888F', 10),
].join(''), { x, y, tour });

/** Les pointes vont vers la gauche ; `ouverture` en degrés. */
export const ciseaux = (x, y, ouverture) => {
	const branche = (sens) => groupe([
		`<path d="M-118 0L10 ${-11 * sens}L10 ${7 * sens}Z" fill="#C9D3D8"/>`,
		trait(`M8 0L62 ${26 * sens}`, C.tomate, 15),
		`<ellipse cx="92" cy="${36 * sens}" rx="34" ry="23" fill="none" stroke="${C.tomate}" stroke-width="13"/>`,
	].join(''), { tour: ouverture * sens });
	return groupe(branche(1) + branche(-1) + rond(6, 0, 7, C.encre), { x, y });
};

const texte = (lignes, x, y, corps, { couleur = C.encre, gras = 800, interligne = 1.08, milieu = false, serre = -0.035 } = {}) =>
	lignes.map((ligne, i) => `<text x="${x}" y="${y + i * corps * interligne}" font-size="${corps}" font-weight="${gras}" letter-spacing="${corps * serre}" fill="${couleur}"${milieu ? ' text-anchor="middle"' : ''}>${ligne}</text>`).join('');
export { texte };

/** Lisible dès la première image : seul un petit glissement l'amène en place. */
export const titre = (lignes, t, options = {}) =>
	lignes.map((ligne, i) => groupe(texte([ligne], options.x ?? 40, (options.y ?? 128) + i * 66, 64, options), { y: (1 - doux(part(t, i * 0.12 - 0.15, 0.6))) * 26 })).join('');

/** Une phrase dans son cadre, en bas, de `de` à `a` secondes. */
export const phrase = (lignes, t, de, a, { fond = C.blanc, couleur = C.encre } = {}) => {
	const vue = Math.min(doux(part(t, de, 0.3)), 1 - part(t, a - 0.2, 0.2));
	if (vue <= 0) return '';
	const h = lignes.length * 40 + 40;
	const haut = 916 - h + (1 - vue) * 18;
	return groupe(rect(36, haut, 468, h, fond, 24) + texte(lignes, 64, haut + 54, 32, { couleur, gras: 650, interligne: 1.25, serre: -0.015 }), { clair: borne(vue) });
};
