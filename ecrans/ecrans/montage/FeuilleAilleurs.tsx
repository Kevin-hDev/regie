// Un fichier venu d'ailleurs : Régie ne copie rien et n'ajoute aucun dossier sans qu'on l'ait choisi.
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { poids } from '../../textes/temps.ts';
import { AJOUTER_SON_DOSSIER, etAutres } from '../../textes/videos.ts';
import { AjoutDossier } from '../videos/Depot.tsx';
import type { Apport, Demande } from './useApport.ts';

const RAYONS = (['musique', 'bruitage', 'voix'] as const).map((valeur) => ({ valeur, texte: T.RAYONS_SONS[valeur] }));

export function FeuilleAilleurs({ demande, apport }: { demande: Demande; apport: Apport }) {
	const { fichiers, remplace } = demande;
	const [rayon, setRayon] = useState<(typeof RAYONS)[number]['valeur']>('musique');
	const [dossier, setDossier] = useState<string | null>(null);
	const images = fichiers.filter(({ genre }) => genre !== 'son');
	const sons = images.length < fichiers.length;
	// Le dossier ajouté, Régie reconnaît les mêmes fichiers et les prend sans copie ; refermé, la question revient.
	if (dossier !== null) return <AjoutDossier lieu={dossier} quandFerme={() => { setDossier(null); apport.renoncer(); void apport.recevoir(fichiers.map(({ lieu }) => lieu), remplace); }} />;
	return (
		<Feuille titre={T.DEPOSE} quandFerme={apport.renoncer} actions={(
			<>
				<Bouton onClick={apport.renoncer}>{RENONCER}</Bouton>
				<Bouton onClick={() => setDossier(fichiers[0].dossier)}>{AJOUTER_SON_DOSSIER}</Bouton>
				<Bouton genre="fort" onClick={() => void apport.accepter(demande, rayon)}>{images.length > 0 ? T.copierACote(poids(images.reduce((total, { octets }) => total + octets, 0))) : T.RANGER_ET_POSER}</Bouton>
			</>
		)}>
			<p>{fr(T.AILLEURS)}</p>
			<ul className="deposes">{fichiers.slice(0, 8).map(({ lieu, nom }) => <li key={lieu}><b className="coupe">{nom}</b></li>)}</ul>
			{fichiers.length > 8 && <p className="discret petit">{etAutres(fichiers.length - 8)}</p>}
			{sons && (
				<>
					<p>{fr(T.SON_AILLEURS)}</p>
					<Capsule nom={T.OU_LE_RANGER} valeur={rayon} choix={RAYONS} quand={setRayon} />
				</>
			)}
		</Feuille>
	);
}
