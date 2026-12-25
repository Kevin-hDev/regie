// Le basilic se coupe au-dessus de deux feuilles, et deux tiges repartent.
import { C, ciseaux, feuille, groupe, phrase, pot, rect, titre, trait } from '../dessins.mjs';
import { doux, elan, entre, part } from '../temps.mjs';

const COUPE = 2.7;
const paire = (y, l, t, i) => feuille(0, y, -66 + Math.sin(t * 1.5 + i) * 3, l, C.feuille, 0.5) + feuille(0, y, 66 - Math.sin(t * 1.5 + i) * 3, l, C.jeune, 0.5);

const sommet = (t) => {
	const chute = part(t, COUPE, 0.9);
	return groupe(trait('M0 0V-118', C.tige, 11) + paire(-52, 84, t, 3) + paire(-110, 62, t, 4) + feuille(0, -112, 0, 56, C.jeune, 0.5), { x: -150 * chute, y: -190 + 520 * chute ** 2, tour: -70 * chute, clair: 1 - part(t, COUPE + 0.6, 0.3) });
};

const repousse = (sens, t) => {
	const force = doux(part(t, COUPE + 0.9 + (sens > 0 ? 0.25 : 0), 2));
	if (force === 0) return '';
	return groupe(trait('M0 0C6 -44 34 -76 40 -150', C.tige, 9, force) + groupe(paire(-62, 62 * elan(force), t, 5), { x: 22, y: -4, tour: 14 }) + groupe(paire(-128, 58 * elan(force), t, 6) + feuille(0, -134, 0, 52 * elan(force), C.jeune, 0.5), { x: 37, y: -16, taille: force }), { y: -176, tailleX: sens });
};

export const basilic = {
	duree: 8.4,
	fond: '#D9EFD0',
	dessiner(t) {
		const venue = doux(part(t, 1.1, 1)) - part(t, COUPE + 0.5, 0.8);
		const ouverture = 24 - 22 * part(t, COUPE - 0.25, 0.25) + 22 * part(t, COUPE + 0.25, 0.3);
		return [
			rect(0, 742, 540, 218, '#A9D39A'),
			`<circle cx="270" cy="470" r="232" fill="#F2FAEC"/>`,
			groupe([trait('M0 10V-192', C.tige, 12), paire(-62, 104, t, 1), paire(-150, 98, t, 2), sommet(t), repousse(-1, t), repousse(1, t)].join(''), { x: 270, y: 606 }),
			pot(270, 606, 236, 170, { couleur: '#F2C14E', ombre: '#D9A32E' }),
			venue > 0 ? ciseaux(entre(venue, 680, 372), 404, ouverture) : '',
			titre(['Ton basilic', 'repart en deux'], t),
			phrase(['Coupe la tige juste', 'au-dessus de deux feuilles.'], t, 0.3, 3.9),
			phrase(['Deux tiges poussent', 'là où tu as coupé.'], t, 3.9, 8.4),
		].join('');
	},
};
