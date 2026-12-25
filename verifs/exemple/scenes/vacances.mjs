// Une ficelle de coton descend du seau jusqu'au pot : l'eau la suit pendant que la semaine passe.
import { C, feuille, groupe, phrase, pot, rect, rond, texte, titre, trait } from '../dessins.mjs';
import { doux, elan, entre, melange, part } from '../temps.mjs';

const JOURS = ['L', 'M', 'M', 'J', 'V', 'S', 'D'];
const FICELLE = 'M160 490C160 340 250 330 262 430S320 606 372 616';

const semaine = (t) => JOURS.map((jour, i) => {
	const passe = elan(part(t, 3.2 + i * 0.52, 0.35));
	return groupe(rond(0, 0, 25, '#FFFFFF') + (passe > 0 ? groupe(rond(0, 0, 25, C.feuille), { taille: passe }) : '') + texte([jour], 0, 9, 25, { couleur: passe > 0.5 ? '#fff' : C.encre, milieu: true, serre: 0 }), { x: 66 + i * 68, y: 268 });
}).join('');

const seau = (t) => {
	const eau = entre(part(t, 2.6, 5), 408, 448);
	return [
		trait('M70 392C70 300 226 300 226 392', C.metal, 7),
		`<path d="M62 388H234L216 540H80Z" fill="#DCEBF2"/>`,
		`<path d="M${62 + (eau - 388) * 0.118} ${eau + Math.sin(t * 3) * 2}H${234 - (eau - 388) * 0.118}L216 540H80Z" fill="${C.eau}"/>`,
		rect(54, 380, 188, 18, C.metal, 9),
	].join('');
};

export const vacances = {
	duree: 8,
	fond: '#FFE08A',
	dessiner(t) {
		const fil = doux(part(t, 0.3, 1.5));
		const long = part(t, 2, 1.1);
		return [
			rect(0, 742, 540, 218, '#F2BE5C'),
			rect(52, 540, 190, 22, C.bois, 6), rect(72, 562, 22, 180, '#8F5C32'), rect(200, 562, 22, 180, '#8F5C32'),
			groupe([trait('M0 10C-8 -40 8 -80 0 -132', C.tige, 10), ...[[-60, -36, 78], [58, -58, 84], [-44, -98, 74], [40, -120, 70], [0, -128, 62]].map(([tour, y, l], i) => feuille(0, y, tour + Math.sin(t * 1.5 + i) * 3, l, i % 2 ? C.jeune : C.feuille))].join(''), { x: 408, y: 618 }),
			pot(400, 618, 184, 134, { terre: melange(part(t, 3.2, 3), '#94735A', C.mouillee) }),
			seau(t),
			trait(FICELLE, '#FFFDF6', 9, fil),
			trait(FICELLE, '#8CC4E6', 5, long),
			semaine(t),
			titre(['Une semaine', 'sans arroser'], t),
			phrase(['Un bout de ficelle en coton,', 'le seau plus haut que le pot.'], t, 0.3, 3.9),
			phrase(['L’eau suit la ficelle,', 'et la terre reste fraîche.'], t, 3.9, 8),
		].join('');
	},
};
