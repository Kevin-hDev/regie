// Le dossier de Régie, l'exemple, la version, et les fiches mises de côté.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { aller } from '../../coquille/route.ts';
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { CONFLITS, DOSSIER_REGIE, EXEMPLE, ILLISIBLES, QUITTER_EXEMPLE, version } from '../../textes/reglages.ts';

function Fiches({ texte, fiches }: { texte: string; fiches: string[] }) {
	if (fiches.length === 0) return null;
	return (
		<div role="group" aria-label={fr(texte)}>
			<p className="petit">{fr(texte)}</p>
			<ul>{fiches.map((fiche) => <li key={fiche} className="discret petit chemin">{fiche}</li>)}</ul>
		</div>
	);
}

export function DossierRegie({ demarrage: { atelier, version_appli, illisibles, conflits } }: { demarrage: Demarrage }) {
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const quitter = () => agir({ type: 'quitter_exemple' }).then(() => aller(''), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<section aria-label={DOSSIER_REGIE}>
			<h2>{fr(DOSSIER_REGIE)}</h2>
			<p className="chemin">{atelier?.lieu}</p>
			{atelier?.exemple && <div className="boutons"><p>{fr(EXEMPLE)}</p><Bouton enCours={enCours} onClick={quitter}>{QUITTER_EXEMPLE}</Bouton></div>}
			<Fiches texte={ILLISIBLES} fiches={illisibles} />
			<Fiches texte={CONFLITS} fiches={conflits} />
			<p className="discret petit">{version(version_appli)}</p>
		</section>
	);
}
