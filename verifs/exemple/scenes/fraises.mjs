// Un pot suspendu se balance ; les fraises rougissent dans le vide, au propre.
import { C, ciseaux, feuille, groupe, phrase, rect, soleil, titre, trait } from '../dessins.mjs';
import { doux, elan, entre, melange, part } from '../temps.mjs';

const GRAINS = [[-9, 14], [9, 14], [0, 24], [-12, 28], [12, 28], [-5, 38], [6, 38]];
const fraise = (x, y, tige, t, retard) => {
	const taille = elan(part(t, 0.3 + retard, 0.7));
	if (taille < 0.02) return '';
	const rouge = part(t, 1.6 + retard, 1.8);
	return groupe([
		trait(`M0 0Q${x > 0 ? 14 : -14} ${tige / 2} 0 ${tige}`, C.tige, 5),
		groupe([
			`<path d="M0 0C30 -6 36 20 22 40Q10 58 0 58Q-10 58 -22 40C-36 20 -30 -6 0 0Z" fill="${melange(rouge, '#EFF0B8', '#E23D3D')}"/>`,
			...GRAINS.map(([gx, gy]) => `<ellipse cx="${gx}" cy="${gy}" rx="1.8" ry="3" fill="#FCE38A"/>`),
			feuille(0, 2, -78, 24, C.feuille), feuille(0, 2, 78, 24, C.feuille), feuille(0, 4, 180, 18, C.feuille),
		].join(''), { y: tige, tour: Math.sin(t * 1.9 + x) * 5, taille }),
	].join(''), { x, y });
};

const touffe = (t) => [[-84, 92], [-58, 118], [-30, 128], [0, 136], [30, 128], [58, 118], [84, 92]].map(([tour, l], i) => feuille(tour * 0.5, -6, tour + Math.sin(t * 1.4 + i) * 3, l, i % 2 ? C.jeune : C.feuille, 0.56)).join('');

export const fraises = {
	duree: 8,
	fond: '#FFF0C9',
	dessiner(t) {
		const coupe = part(t, 5.9, 0.7);
		const venue = doux(part(t, 4.5, 0.9)) - part(t, 6.5, 0.7);
		const stolon = groupe(trait('M112 26C176 60 186 160 170 250', '#D0785A', 6, doux(part(t, 0.4, 3))) + groupe(feuille(0, 0, -50, 40, C.jeune) + feuille(0, 0, 50, 40, C.jeune) + feuille(0, 0, 0, 44, C.feuille), { x: 170, y: 252, taille: elan(part(t, 2.4, 0.7)) }), { y: 420 * coupe ** 2, clair: 1 - part(coupe, 0.7, 0.3) });
		return [
			soleil(88, 340, 44, t, '#FFCB52'),
			`<path d="M0 760Q135 716 270 752T540 742V960H0Z" fill="#F6D98F"/>`,
			rect(0, 236, 540, 13, C.bois),
			groupe([
				trait('M-112 6L0 -246M112 6L0 -246', '#8B6B4A', 5),
				touffe(t),
				stolon,
				`<path d="M-136 0H136Q132 118 0 126Q-132 118 -136 0Z" fill="#4F9FB5"/><path d="M-136 0H136L134 22H-134Z" fill="#3E8799"/>`,
				fraise(-92, 12, 76, t, 0), fraise(-34, 14, 128, t, 0.4), fraise(30, 14, 92, t, 0.8), fraise(84, 12, 134, t, 1.2),
			].join(''), { x: 262, y: 490, tour: Math.sin(t * 1.1) * 2.6 }),
			venue > 0.01 ? groupe(ciseaux(0, 0, 16 - 14 * part(t, 5.65, 0.25) + 12 * part(t, 6.1, 0.3)), { x: entre(venue, 660, 408), y: entre(venue, 900, 604), tour: 70 }) : '',
			titre(['Des fraises', 'la tête en bas'], t),
			phrase(['Suspendues, elles ne', 'touchent jamais la terre.'], t, 0.3, 4.1),
			phrase(['Coupe les longues tiges :', 'tu auras plus de fraises.'], t, 4.1, 8),
		].join('');
	},
};
