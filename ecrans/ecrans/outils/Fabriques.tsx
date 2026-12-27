// Ce qui se fabrique, et ce qui s'est fabriqué depuis l'ouverture de Régie, le plus récent d'abord.
import { Ellipsis } from 'lucide-react';
import { useQueryClient } from '@tanstack/react-query';
import type { DragEvent } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { Progres } from '../../composants/Progres.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { deuxPoints } from '../../langue/ponctuation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { SUR_MAC } from '../../plateforme/surMac.ts';
import type { Transformation } from '../../plateforme/contrat/Transformation.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { EN_ATTENTE, travailEnCours } from '../../textes/coquille.ts';
import { ENVOYER } from '../../textes/envoi.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/outils.ts';
import { ARRETER, actionsSur, montrerDans } from '../../textes/video.ts';
import { useEnvoyer } from '../envoi/useEnvoyer.ts';
import { ajouterAuxOutils } from './liste.ts';


function Ligne({ faite }: { faite: Transformation }) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	const envoyer = useEnvoyer();
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const { id } = faite.travail;
	// L'avancée se lit dans les travaux : la liste des fabrications n'est relue qu'à la fin.
	const etat = travaux?.find((un) => un.id === id)?.etat ?? faite.travail.etat;
	const cible = { type: 'ouvrage', travail: id } as const;
	const recommencer = () => agir({ type: 'transformer', fichiers: [faite.fichier], outil: faite.outil }).then(() => client.invalidateQueries({ queryKey: cleDe({ type: 'transformations' }) }), signaler);
	const glisser = (evenement: DragEvent) => { evenement.preventDefault(); plateforme.glisser([cible]).catch(signaler); };
	const fini = etat.type === 'fini' && faite.ouvrage !== null ? faite.ouvrage : null;
	const nom = fini?.nom ?? faite.nom;
	return (
		<li draggable={fini !== null} onDragStart={fini ? glisser : undefined}>
			<div>
				<p className="coupe">{nom}</p>
				<p className="discret petit">{T.outilEnMots(faite.outil)}</p>
				{(etat.type === 'en_attente' || etat.type === 'en_cours') && (
					<>
						<p className="petit">{fr(etat.type === 'en_cours' ? travailEnCours(faite.nom, etat.part) : EN_ATTENTE)}</p>
						{etat.type === 'en_cours' && <Progres nom={faite.nom} part={etat.part} />}
					</>
				)}
				{fini && <p className="petit">{T.termine(fini.octets, faite.octets)}</p>}
				{fini?.rangement === 'sorties' && <p className="discret petit">{T.SORTIES}</p>}
				{etat.type === 'echec' && <p className="souci petit" role="alert">{fr(etat.message)}</p>}
				{etat.type === 'arrete' && <p className="discret petit">{T.ARRETE}</p>}
			</div>
			<div className="gestes">
				{(etat.type === 'en_attente' || etat.type === 'en_cours') && <Bouton aria-label={fr(deuxPoints(ARRETER, nom))} enCours={enCours} onClick={() => agir({ type: 'arreter_travail', travail: id }).catch(signaler)}>{ARRETER}</Bouton>}
				{(etat.type === 'echec' || etat.type === 'arrete') && <Bouton aria-label={fr(deuxPoints(T.RECOMMENCER, nom))} enCours={enCours} onClick={recommencer}>{T.RECOMMENCER}</Bouton>}
				{fini && (
					<>
						<Bouton onClick={() => plateforme.montrer(cible).catch(signaler)}>{montrerDans(SUR_MAC)}</Bouton>
						<Menu nom={actionsSur(nom)} icone={Ellipsis} sections={[{ entrees: [
							{ cle: 'envoyer', texte: ENVOYER, faire: () => envoyer([cible]) },
							{ cle: 'reprendre', texte: T.REPRENDRE, faire: () => ajouterAuxOutils([cible], dire) },
						] }]} />
					</>
				)}
			</div>
		</li>
	);
}

export function Fabriques() {
	const { donnees, etat, reessayer } = useLecture({ type: 'transformations' });
	return (
		<section className="fabriques" aria-labelledby="titre-fabriques">
			<h2 id="titre-fabriques">{T.FABRIQUES}</h2>
			<Zone etat={etat} vide={!donnees?.length} reessayer={reessayer} siVide={<Message texte={T.RIEN_FABRIQUE} />}>
				<ul>{donnees?.map((faite) => <Ligne key={faite.travail.id} faite={faite} />)}</ul>
			</Zone>
		</section>
	);
}
