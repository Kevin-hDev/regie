// Les publications dont Régie n'a pas la vidéo : elles se rangent sans rien demander, et se relient si l'utilisateur en reconnaît une.
import { Bouton } from '../../composants/Bouton.tsx';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { Lignes, type PropsLignes } from './Lignes.tsx';

export function SansVideo({ ouvert, basculer, ...lignes }: PropsLignes & { ouvert: boolean; basculer: () => void }) {
	return (
		<section>
			<h2>{fr(T.sansVideo(lignes.publications))}</h2>
			<p className="discret">{fr(T.SANS_VIDEO_AIDE)}</p>
			<Bouton genre="lien" aria-expanded={ouvert} onClick={basculer}>{ouvert ? T.REPLIER : T.VOIR_LA_LISTE}</Bouton>
			{ouvert && <Lignes {...lignes} />}
		</section>
	);
}
