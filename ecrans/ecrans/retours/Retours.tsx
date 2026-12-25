// Les retours ouverts de toutes les vidéos, vidéo par vidéo.
import { Message, Zone } from '../../composants/Zone.tsx';
import { useMorceaux } from '../../composants/useMorceaux.ts';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/retours.ts';
import { UneVideo } from './UneVideo.tsx';
import './retours.css';

export function Retours() {
	const { donnees, etat, reessayer } = useLecture({ type: 'videos' });
	const videos = donnees?.filter(({ retours_ouverts }) => retours_ouverts > 0) ?? [];
	const { visibles, reste, fin } = useMorceaux(videos.length, 'retours');
	return (
		<Ecran titre={TITRES.retours} outils={<RechercheGlobale />}>
			<Zone etat={etat} vide={videos.length === 0} reessayer={reessayer} siVide={<Message texte={T.AUCUN_OUVERT} />}>
				<div className="retours-reunis">
					<p className="discret petit">{fr(T.SEULS_OUVERTS)}</p>
					<ul aria-label={T.LISTE}>{videos.slice(0, visibles).map((video) => <UneVideo key={video.id} video={video} />)}</ul>
					{reste && <div key={visibles} ref={fin} aria-hidden />}
				</div>
			</Zone>
		</Ecran>
	);
}
