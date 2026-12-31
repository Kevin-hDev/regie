// Les parties de l'image que les boutons d'un réseau recouvrent, dessinées par-dessus elle.
import { RESEAUX } from '../../../plateforme/contrat/reseaux.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import './controle.css';

/** Ceux dont Régie sait où sont les boutons. */
export const CONNUS = RESEAUX.filter(({ zones }) => zones.length > 0);

export const zonesDe = (reseau: Reseau) => RESEAUX.find((connu) => connu.reseau === reseau)?.zones ?? [];

const part = (valeur: number) => `${valeur * 100}%`;

export function ZonesCachees({ reseau }: { reseau: Reseau }) {
	return (
		<div className="zones-cachees" aria-hidden>
			{zonesDe(reseau).map(({ x, y, largeur, hauteur }, rang) => <i key={rang} style={{ left: part(x), top: part(y), width: part(largeur), height: part(hauteur) }} />)}
		</div>
	);
}
