// Ce que Régie sait d'un son trouvé : peu, tant qu'il n'est pas ajouté. Ni licence ni preuve à montrer.
import { useRef } from 'react';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import { Bouton } from '../../composants/Bouton.tsx';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import { Ecoute, type Liaison } from '../../son/Ecoute.tsx';
import { RETIRER } from '../../textes/automations.ts';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { ABSENT } from '../../textes/reglages.ts';
import { retirerLeDossier } from '../../textes/sons.ts';
import { duree } from '../../textes/temps.ts';
import { PrendreSon } from './PrendreSon.tsx';
import { sousDossier } from './useRetraitSon.ts';

type Props = {
	son: SonTrouve; rayon: Rayon; /** null : absent de l'ordinateur. */ adresse: string | null; liaison: Liaison; quandPris: (id: string) => void;
	/** toutLeDossier : avec tous les sons de son sous-dossier. */ quandRetirer: (toutLeDossier: boolean) => void;
};

export function FicheTrouvee({ son, rayon, adresse, liaison, quandPris, quandRetirer }: Props) {
	const zone = useRef<HTMLDivElement>(null);
	useRetourDansEcran(zone);
	const { titre, dossier, mesures } = son;
	return (
		<div ref={zone} className="fiche-element">
			<div>
				<h2>{fr(titre)}</h2>
				<p className="discret">{fr(dossier)}</p>
			</div>
			{adresse === null ? <p className="discret">{fr(ABSENT)}</p> : <Ecoute adresse={adresse} dureeS={mesures?.duree_s ?? null} titre={titre} {...liaison} />}
			{mesures && <dl className="fiche-lue"><dt>{fr(T.DETAILS.duree)}</dt><dd>{duree(mesures.duree_s)}</dd></dl>}
			<p className="discret">{fr(T.POUR_NOTER)}</p>
			<div className="gestes">
				<PrendreSon son={son} rayon={rayon} quandPris={quandPris} />
				<Bouton onClick={() => quandRetirer(false)}>{RETIRER}</Bouton>
				{sousDossier(son) !== '' && <Bouton genre="lien" className="retirer-dossier" onClick={() => quandRetirer(true)}>{retirerLeDossier(sousDossier(son).split('/').pop()!)}</Bouton>}
			</div>
		</div>
	);
}
