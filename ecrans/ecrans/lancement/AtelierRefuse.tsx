// Le dossier de Régie est là mais ne s'ouvre pas : on dit pourquoi, et on peut en prendre un autre sans toucher à celui-ci.
import { TriangleAlert } from 'lucide-react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { AUTRE_DOSSIER } from '../../textes/lancement.ts';
import { useDesigner } from './useDesigner.ts';
import './lancement.css';

export function AtelierRefuse({ cause, reessayer }: { cause: string; reessayer: () => void }) {
	// Dans un dossier vide, un atelier neuf se crée, avec les étapes proposées d'office au premier lancement.
	const { designer, enCours, erreur } = useDesigner((agir, lieu) => agir({ type: 'choisir_atelier', lieu, modele: 'video_courte' }));
	return (
		<Message icone={TriangleAlert} texte={cause} action={
			<>
				{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
				<div className="pied">
					<Bouton enCours={enCours} onClick={designer}>{AUTRE_DOSSIER}</Bouton>
					<Bouton onClick={reessayer}>{REESSAYER}</Bouton>
				</div>
			</>
		} />
	);
}
