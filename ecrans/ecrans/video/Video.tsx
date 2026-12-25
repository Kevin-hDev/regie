// L'écran d'une vidéo : lit son détail, puis laisse la place au lecteur et à ses volets.
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { lien } from '../../coquille/route.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { TITRES } from '../../textes/ecrans.ts';
import * as T from '../../textes/video.ts';
import { Finition } from './Finition.tsx';

export function Video({ id, parametres }: { id: string; parametres: URLSearchParams }) {
	const { donnees, etat, reessayer } = useLecture({ type: 'video', video: id });
	// D'abord : la vidéo d'avant reste en mémoire, mais plus aucun geste n'y répond.
	const retiree = etat.erreur?.code === 'introuvable';
	if (donnees !== undefined && !retiree) return <Finition key={id} detail={donnees} etat={etat} reessayer={reessayer} parametres={parametres} />;
	return (
		<Ecran titre={TITRES.video}>
			{retiree
				? <Message texte={T.AUCUNE_VIDEO} action={<a href={lien('videos/toutes')}>{T.VOIR_TOUTES}</a>} />
				: <Zone etat={etat} vide reessayer={reessayer} siVide={<Message texte={T.AUCUNE_VIDEO} />}>{null}</Zone>}
		</Ecran>
	);
}
