// Quand le fichier ne se lit pas ici : en préparer une copie, avec son avancement et son arrêt.
import { LoaderCircle, TriangleAlert } from 'lucide-react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import type { Travail } from '../../plateforme/contrat/Travail.ts';
import * as T from '../../textes/video.ts';

type Props = { travail: Travail | null; erreur: string | null; preparer: () => void; arreter: () => void; recharger: () => void };

export function Illisible({ travail, erreur, preparer, arreter, recharger }: Props) {
	const etat = travail?.etat;
	if (etat?.type === 'en_attente' || etat?.type === 'en_cours') {
		return <Message icone={LoaderCircle} tourne texte={etat.type === 'en_cours' ? T.copieEnCours(etat.part) : T.ATTENTE_COPIE} action={<Bouton onClick={arreter}>{T.ARRETER}</Bouton>} />;
	}
	const texte = erreur ?? (etat?.type === 'echec' ? etat.message : etat?.type === 'arrete' ? T.COPIE_ARRETEE : T.ILLISIBLE);
	return (
		<Message icone={TriangleAlert} texte={texte} action={
			<div className="boutons">
				<Bouton genre="fort" onClick={preparer}>{T.PREPARER}</Bouton>
				<Bouton onClick={recharger}>{T.REESSAYER_LECTURE}</Bouton>
			</div>
		} />
	);
}
