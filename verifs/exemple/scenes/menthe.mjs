// La menthe envahit la jardinière par-dessous, puis part dans son pot.
import { C, feuille, groupe, phrase, pot, rect, rond, titre, trait } from '../dessins.mjs';
import { doux, elan, entre, part } from '../temps.mjs';

const brin = (x, y, haut, t, i, taille) => groupe([
	trait(`M0 6V${-haut}`, '#2F7A57', 8),
	...[0.35, 0.65, 0.95].flatMap((h, j) => [-1, 1].map((sens) => feuille(0, -haut * h, sens * (62 - j * 12) + Math.sin(t * 1.6 + i + j) * 3, 56 - j * 9, sens > 0 ? '#5DBB8A' : '#3E9E70', 0.5))),
	feuille(0, -haut, 0, 36, '#7FD3A5', 0.5),
].join(''), { x, y, taille });

const fleur = (x, y, t, force) => groupe([
	trait('M0 6V-96', C.tige, 7),
	feuille(0, -40, -58, 44, C.jeune), feuille(0, -30, 58, 44, C.jeune),
	groupe(Array.from({ length: 7 }, (_, i) => groupe(`<ellipse cx="0" cy="-21" rx="11" ry="17" fill="#F7B7CF"/>`, { tour: (i * 360) / 7 })).join('') + rond(0, 0, 11, C.soleil), { y: -104 }),
].join(''), { x, y, taille: force, tour: (1 - force) * 34 + Math.sin(t * 1.3 + x) * 2 });

export const menthe = {
	duree: 7.6,
	fond: '#1F5C46',
	dessiner(t) {
		const depart = doux(part(t, 4, 0.9));
		const envahi = part(t, 0.5, 2.6) * (1 - depart);
		const etouffe = entre(envahi, 1, 0.62);
		const jardiniere = { x: 500 * (1 - entre(depart, 1, 0.66)), y: 742 * (1 - entre(depart, 1, 0.66)), taille: entre(depart, 1, 0.66) };
		const racines = trait('M104 640C150 690 196 640 238 676S330 646 372 682S430 650 452 664', '#BFE3CF', 6, envahi);
		return [
			rect(0, 742, 540, 218, '#174836'),
			`<circle cx="270" cy="480" r="240" fill="#2A7056"/>`,
			groupe([
				fleur(258, 596, t, etouffe), fleur(420, 596, t, etouffe),
				...[[190, 86, 0.9], [330, 104, 1.6], [378, 74, 2.2], [462, 92, 2.6]].map(([x, h, quand], i) => { const taille = elan(part(t, quand, 0.5)) * (1 - depart); return taille > 0.02 ? brin(x, 596, h, t, i, taille) : ''; }),
				rect(54, 596, 440, 146, '#E8A25C', 18), rect(66, 616, 416, 110, C.terre, 10), racines,
			].join(''), jardiniere),
			groupe(pot(0, 0, 168, 132, { couleur: '#F4EBDD', ombre: '#D9C9B0' }), { x: 112, y: entre(depart, 1010, 610), clair: depart }),
			brin(entre(depart, 118, 112), entre(depart, 596, 612) - Math.sin(Math.PI * depart) * 90, 150, t, 9, entre(depart, 0.96, 1.18)),
			titre(['La menthe', 'vit toute seule'], t, { couleur: C.creme }),
			phrase(['En trois mois, elle prend', 'la place des voisines.'], t, 0.3, 3.9),
			phrase(['Donne-lui son pot à elle.', 'Les autres respirent.'], t, 3.9, 7.6),
		].join('');
	},
};
