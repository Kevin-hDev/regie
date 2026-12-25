// Le doigt dans la terre décide : sèche, l'arrosoir vient ; encore fraîche, on attend.
import { C, arrosoir, feuille, goutte, groupe, phrase, pot, rect, titre, trait } from '../dessins.mjs';
import { doux, entre, melange, part } from '../temps.mjs';

const doigt = (t) => {
	const bas = doux(part(t, 0.7, 0.8)) - doux(part(t, 2.3, 0.5));
	const main = [rect(-22, -190, 44, 190, C.peau, 22), rect(-14, -40, 28, 28, '#F7D3B8', 12), rect(-48, -268, 176, 116, C.peau, 46), rect(96, -276, 460, 132, C.eau, 24)].join('');
	return groupe(main, { x: entre(doux(part(t, 2.6, 0.6)), 340, 800), y: entre(bas, 540, 614) });
};

const plante = (t) => {
	const soif = 1 - doux(part(t, 4.3, 1.4));
	return groupe([
		trait(`M0 10C-4 -60 ${-26 * soif} -120 ${-34 * soif} ${-176 + 26 * soif}`, C.tige, 11),
		...[[-56, 0.4, 92], [54, 0.55, 96], [-34, 0.95, 84], [30, 1, 88]].map(([tour, haut, l], i) => feuille(-34 * soif * haut, (-176 + 26 * soif) * haut, tour * (1 + soif * 1.1) + Math.sin(t * 1.5 + i) * 3, l, melange(1 - soif, '#B5AE5C', i % 2 ? C.jeune : C.feuille))),
	].join(''), { x: 190, y: 592 });
};

export const arrosage = {
	duree: 7.8,
	fond: '#CFE8F5',
	dessiner(t) {
		const mouille = part(t, 4.1, 1.2);
		const verse = doux(part(t, 3, 0.8)) - doux(part(t, 5.9, 0.7));
		return [
			rect(0, 742, 540, 218, '#9CC8DE'),
			`<circle cx="256" cy="490" r="226" fill="#EAF6FC"/>`,
			plante(t),
			doigt(t),
			pot(256, 592, 280, 184, { couleur: '#F28C5B', ombre: '#D9703F', terre: melange(mouille, '#B08A66', C.mouillee) }),
			...Array.from({ length: 10 }, (_, i) => {
				const chute = ((t - 3.8 - i * 0.19) % 0.95) / 0.95;
				return t < 3.8 + i * 0.19 || t > 5.9 + i * 0.03 ? '' : goutte(278 + (i % 5) * 10 - 6 * chute, entre(chute ** 1.6, 392, 584), 0.62);
			}),
			verse > 0.01 ? arrosoir(entre(verse, 720, 424), 356, -20 * verse) : '',
			titre(['Un doigt dans', 'la terre'], t),
			phrase(['Enfonce-le de 2 cm :', 'sec ou encore frais ?'], t, 0.2, 2.9),
			phrase(['Sec, tu arroses', 'tout doucement au pied.'], t, 2.9, 5.6),
			phrase(['Encore frais ?', 'Tu regardes demain.'], t, 5.6, 7.8),
		].join('');
	},
};
