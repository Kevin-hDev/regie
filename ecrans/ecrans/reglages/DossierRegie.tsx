// Le dossier de Régie, l'exemple, la version, et les fiches mises de côté.
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import { fr } from '../../textes/francais.ts';
import { DANS_L_EXEMPLE, fichiersGardes } from '../../textes/lancement.ts';
import { CONFLITS, DOSSIER_REGIE, ILLISIBLES, version } from '../../textes/reglages.ts';
import { QuitterExemple } from '../lancement/QuitterExemple.tsx';

function Fiches({ texte, fiches }: { texte: string; fiches: string[] }) {
	if (fiches.length === 0) return null;
	return (
		<div role="group" aria-label={fr(texte)}>
			<p className="petit">{fr(texte)}</p>
			<ul>{fiches.map((fiche) => <li key={fiche} className="discret petit chemin">{fiche}</li>)}</ul>
		</div>
	);
}

export function DossierRegie({ demarrage: { atelier, version_appli, illisibles, conflits, exemple_garde } }: { demarrage: Demarrage }) {
	return (
		<section aria-label={DOSSIER_REGIE}>
			<h2>{fr(DOSSIER_REGIE)}</h2>
			<p className="chemin">{atelier?.lieu}</p>
			{atelier?.exemple && <div className="boutons"><p>{fr(DANS_L_EXEMPLE)}</p><QuitterExemple /></div>}
			{exemple_garde && <p className="petit chemin">{fr(fichiersGardes(exemple_garde))}</p>}
			<Fiches texte={ILLISIBLES} fiches={illisibles} />
			<Fiches texte={CONFLITS} fiches={conflits} />
			<p className="discret petit">{version(version_appli)}</p>
		</section>
	);
}
