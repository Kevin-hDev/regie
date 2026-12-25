// La terre vue en coupe : les jours défilent, le radis grossit.
import { C, feuille, groupe, phrase, rect, rond, texte, titre, trait } from '../dessins.mjs';
import { borne, doux, elan, entre, part } from '../temps.mjs';

const SOL = 560;
const radis = (x, t, retard) => {
	const sorti = part(t, 1.1 + retard, 1.2);
	const gros = doux(part(t, 2.4 + retard, 3.6));
	const r = entre(gros, 3, 47);
	return groupe([
		trait(`M0 ${r * 0.9}C4 ${r + 26} -6 ${r + 50} 3 ${r + 82}`, '#F3B8CB', 5, doux(part(t, 1.6 + retard, 2.4))),
		gros > 0 ? `<ellipse cx="0" cy="${r * 0.5}" rx="${r}" ry="${r * 1.06}" fill="${C.radis}"/><path d="M${-r * 0.62} ${r * 1.2}Q0 ${r * 1.9} ${r * 0.62} ${r * 1.2}Q0 ${r * 1.42} ${-r * 0.62} ${r * 1.2}Z" fill="#fff"/>${rond(-r * 0.38, r * 0.12, r * 0.16, '#ffffff66')}` : rond(0, 24 * (1 - sorti), 8, '#C99A5B'),
		...[[-34, 0.8], [0, 1], [34, 0.8]].map(([tour, part_]) => feuille(0, -r * 0.45, tour + Math.sin(t * 1.7 + x + tour) * 3, entre(gros, 40, 128) * part_ * elan(sorti), tour === 0 ? C.feuille : C.jeune, 0.34)),
	].join(''), { x, y: SOL + 22 - 22 * gros });
};

export const radisEnPot = {
	duree: 8.6,
	fond: '#FFDCE4',
	dessiner(t) {
		const jour = Math.round(entre(borne((t - 0.9) / 5.2), 1, 25));
		return [
			rect(0, SOL, 540, 400, C.terre),
			`<path d="M0 ${SOL + 6}Q60 ${SOL - 14} 135 ${SOL + 2}T270 ${SOL}T405 ${SOL + 3}T540 ${SOL}V${SOL + 40}H0Z" fill="${C.terre}"/>`,
			...[[60, 640], [180, 735], [330, 690], [470, 742], [240, 640], [500, 630], [120, 760], [400, 620]].map(([x, y], i) => rond(x, y, 4 + (i % 3) * 2, '#7A5541')),
			radis(112, t, 0), radis(270, t, 0.25), radis(428, t, 0.5),
			titre(['Des radis', 'en 25 jours'], t),
			groupe(rect(-74, -40, 148, 80, C.radis, 40) + texte([`Jour ${jour}`], 0, 12, 34, { couleur: '#fff', milieu: true }), { x: 426, y: 268, taille: 1 + 0.05 * Math.sin(Math.PI * part(t, 6, 0.5)) }),
			phrase(['Une graine tous les 3 cm,', 'à 1 cm sous la terre.'], t, 0.3, 4),
			phrase(['Récolte dès que la boule', 'sort un peu de la terre.'], t, 5.1, 8.6),
		].join('');
	},
};
