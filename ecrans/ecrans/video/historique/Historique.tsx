// Ce qui a été fait sur cette vidéo, et de quoi revenir à n'importe lequel de ces moments.
import { useState } from 'react';
import { Feuille } from '../../../composants/Feuille.tsx';
import { Zone } from '../../../composants/Zone.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAvis } from '../../../composants/Avis.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { ActionPassee } from '../../../plateforme/contrat/ActionPassee.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/historique.ts';
import { PAR } from '../../../textes/reglages.ts';
import { jourHeure } from '../../../textes/temps.ts';
import './historique.css';

const MONTREES = 100;

export function Historique({ video, fermer }: { video: Id; fermer: () => void }) {
	const { donnees, etat, reessayer } = useLecture({ type: 'historique', video });
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const [erreur, setErreur] = useState<string | null>(null);
	const passees = (donnees ?? []).slice(0, MONTREES);
	const annulees = passees.filter(({ annulee }) => annulee);
	const faites = passees.filter(({ annulee }) => !annulee);
	const ici = faites[0]?.id;
	// Revenir défait, ou refait, une action après l'autre : seule la première sur le chemin peut l'empêcher. Plus loin,
	// `annulable` est toujours faux, puisque la vidéo a changé depuis.
	const bouche = [faites[0], passees.slice(0, ici === undefined ? undefined : passees.indexOf(faites[0])).at(-1)].filter((action) => action !== undefined && !action.annulable);
	const ferme = (action: ActionPassee | null) => bouche.some((une) => une!.annulee === (action?.annulee ?? false));
	const revenir = (action: ActionPassee | null) => {
		if (enCours) return;
		if (ferme(action)) return setErreur(T.PLUS_ANNULABLE);
		setErreur(null);
		aSonTour(video, () => agir({ type: 'revenir_a', video, action: action?.id ?? null })).then(() => {
			dire(action === null ? T.REVENU_AVANT : T.revenuA(action.quoi));
			fermer();
		}, (cause: unknown) => setErreur(enErreur(cause).message));
	};
	const moment = (action: ActionPassee) => {
		const dit = <><span>{fr(action.quoi)}</span><span className="discret petit">{jourHeure(action.le)}, {PAR[action.par]}</span>{bouche.includes(action) && <span className="discret petit">{fr(T.PLUS_ANNULABLE)}</span>}</>;
		return (
			<li key={action.id}>
				{action.id === ici
					? <div className="moment" aria-current="step">{dit}<strong className="petit">{T.ICI}</strong></div>
					: <button type="button" className="moment" aria-disabled={enCours || ferme(action) || undefined} onClick={() => revenir(action)}><span className="lu-seulement">{fr(T.REVENIR_A)}</span>{dit}</button>}
			</li>
		);
	};
	const liste = (nom: string, actions: ActionPassee[], fin = false) => (
		<section aria-label={nom} data-annulees={nom === T.ANNULEES || undefined}>
			<h3>{nom}</h3>
			<ul className="moments">
				{actions.map(moment)}
				{fin && <li>{ici === undefined ? <div className="moment" aria-current="step"><span>{fr(T.AVANT_TOUT)}</span><strong className="petit">{T.ICI}</strong></div> : <button type="button" className="moment" aria-disabled={enCours || ferme(null) || undefined} onClick={() => revenir(null)}><span>{fr(T.AVANT_TOUT)}</span></button>}</li>}
			</ul>
		</section>
	);
	return (
		<Feuille titre={T.HISTORIQUE} quandFerme={fermer}>
			{erreur !== null && <p className="souci" role="alert">{fr(erreur)}</p>}
			<Zone etat={etat} vide={passees.length === 0} siVide={T.RIEN} reessayer={reessayer}>
				<div className="historique-video">
					{annulees.length > 0 && liste(T.ANNULEES, annulees)}
					{liste(T.FAITES, faites, donnees !== undefined && donnees.length <= MONTREES)}
				</div>
			</Zone>
		</Feuille>
	);
}
