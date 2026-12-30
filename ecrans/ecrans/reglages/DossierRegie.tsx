// Le dossier de Régie, l'exemple, et les fiches mises de côté.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { DANS_L_EXEMPLE, fichiersGardes } from '../../textes/lancement.ts';
import { CONFLITS, DEPLACER, DOSSIER_AIDE, DOSSIER_REGIE, ILLISIBLES, deplace } from '../../textes/reglages.ts';
import { useDesigner } from '../lancement/useDesigner.ts';
import { QuitterExemple } from '../lancement/QuitterExemple.tsx';
import { Nouvelles } from './Nouvelles.tsx';

function Fiches({ texte, fiches }: { texte: string; fiches: string[] }) {
	if (fiches.length === 0) return null;
	return (
		<div role="group" aria-label={fr(texte)}>
			<p className="petit">{fr(texte)}</p>
			<ul>{fiches.map((fiche) => <li key={fiche} className="discret petit chemin">{fiche}</li>)}</ul>
		</div>
	);
}

/** Celui qui contient `lieu`, écrit comme le système l'écrit : la racine d'un disque garde sa barre. */
function dessus(lieu: string): string {
	const barre = Math.max(lieu.lastIndexOf('/'), lieu.lastIndexOf('\\'));
	return lieu.slice(0, /^([A-Za-z]:)?$/.test(lieu.slice(0, barre)) ? barre + 1 : barre);
}

function Deplacer({ lieu }: { lieu: string }) {
	const dire = useAvis();
	const { designer, enCours, erreur } = useDesigner(async (agir, vers) => {
		const { lieu: neuf } = await agir({ type: 'deplacer_atelier', lieu: vers });
		dire(deplace(neuf), { annuler: () => void agir({ type: 'deplacer_atelier', lieu: dessus(lieu) }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true })) });
	});
	return (
		<>
			<p className="discret petit">{fr(DOSSIER_AIDE)}</p>
			<div className="boutons"><Bouton enCours={enCours} onClick={() => void designer()}>{DEPLACER}</Bouton></div>
			{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
		</>
	);
}

export function DossierRegie({ demarrage: { atelier, illisibles, conflits, exemple_garde } }: { demarrage: Demarrage }) {
	return (
		<section aria-label={DOSSIER_REGIE}>
			<h2>{fr(DOSSIER_REGIE)}</h2>
			<p className="chemin">{atelier?.lieu}</p>
			{atelier && !atelier.exemple && <Deplacer lieu={atelier.lieu} />}
			{atelier && !atelier.exemple && <Nouvelles source={null} nom={null} naissent={atelier.sans_projet} />}
			{atelier?.exemple && <div className="boutons"><p>{fr(DANS_L_EXEMPLE)}</p><QuitterExemple /></div>}
			{exemple_garde && <p className="petit chemin">{fr(fichiersGardes(exemple_garde))}</p>}
			<Fiches texte={ILLISIBLES} fiches={illisibles} />
			<Fiches texte={CONFLITS} fiches={conflits} />
		</section>
	);
}
