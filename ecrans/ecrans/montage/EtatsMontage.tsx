// Quand il n'y a pas de montage à montrer : il se lit, il manque, il est abîmé ou d'une Régie plus récente.
import { Scissors, TriangleAlert } from 'lucide-react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useAvis } from '../../composants/Avis.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/montage.ts';
import { leJour } from '../../textes/bibliotheque.ts';

type Lu = ReturnType<typeof useLecture<'lire_montage'>>;

export function EtatsMontage({ video, titre, lu: { donnees, etat, reessayer } }: { video: string; titre: string; lu: Lu }) {
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const faire = (type: 'monter' | 'reprendre_montage') => agir({ type, video }).then(reessayer, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	const jour = donnees?.type === 'illisible' && /^\d{4}-\d{2}-\d{2}/.test(donnees.sauvegarde ?? '') ? leJour(donnees.sauvegarde!.slice(0, 10)) : null;
	return (
		<Ecran titre={titre}>
			<Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}>
				{donnees?.type === 'aucun' && <Message icone={Scissors} texte={T.PAS_DE_MONTAGE} action={<Bouton genre="fort" enCours={enCours} onClick={() => void faire('monter')}>{T.MONTER}</Bouton>} />}
				{donnees?.type === 'illisible' && <Message icone={TriangleAlert} texte={jour === null ? T.ILLISIBLE_SANS_SAUVEGARDE : T.ILLISIBLE} action={<Bouton genre="fort" enCours={enCours} onClick={() => void faire('reprendre_montage')}>{jour === null ? T.REPARTIR_DE_LA_VIDEO : T.reprendreLaSauvegarde(jour)}</Bouton>} />}
				{donnees?.type === 'trop_recent' && <Message icone={TriangleAlert} texte={T.TROP_RECENT} />}
			</Zone>
		</Ecran>
	);
}
