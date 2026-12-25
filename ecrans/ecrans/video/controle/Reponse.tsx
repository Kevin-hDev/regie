// En haut du volet : la réponse du contrôle, et où en est la mesure de l'image et du son.
import { CircleAlert, CircleCheck, CircleDashed, LoaderCircle, type LucideIcon } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { EtatAnalyse } from '../../../plateforme/contrat/EtatAnalyse.ts';
import * as T from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import { reponseDe, type Reponse as Dite } from './reponse.ts';
import type { Analyse } from './useAnalyse.ts';

const MARQUES: Record<Dite['genre'], LucideIcon> = { prete: CircleCheck, manque: CircleAlert, en_cours: LoaderCircle, pas_verifiee: CircleDashed };
const RIEN_A_DIRE = { faite: true, sans_objet: true, en_cours: false, a_faire: false, ratee: false } satisfies Record<EtatAnalyse, boolean>;

function phraseDe(etat: EtatAnalyse, { part, echec }: Analyse): string {
	if (etat === 'en_cours') return part === null ? T.MESURE : T.mesureA(part);
	return etat === 'ratee' ? T.mesureRatee(echec ?? T.SANS_CAUSE) : T.MESURE_A_FAIRE;
}

export function Reponse({ controle, analyse }: { controle: Controle; analyse: Analyse }) {
	const { genre, texte } = reponseDe(controle);
	const Marque = MARQUES[genre];
	const etat = controle.analyse;
	return (
		<section className="reponse-controle" data-genre={genre} data-cle="reponse" tabIndex={-1}>
			<p role="status"><Marque className={`icone marque ${genre === 'en_cours' ? 'tourne' : ''}`} aria-hidden /><b>{fr(texte)}</b></p>
			{!RIEN_A_DIRE[etat] && (
				<>
					<p className="discret">{fr(phraseDe(etat, analyse))}</p>
					{etat !== 'en_cours' ? <Bouton enCours={analyse.enCours} onClick={analyse.verifier}>{T.VERIFIER}</Bouton> : analyse.arreter && <Bouton enCours={analyse.enCours} onClick={analyse.arreter}>{T.ARRETER}</Bouton>}
				</>
			)}
			{analyse.erreur !== null && <p className="erreur" role="alert">{fr(analyse.erreur)}</p>}
		</section>
	);
}
