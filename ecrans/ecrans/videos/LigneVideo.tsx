import { Affiche } from '../../composants/Affiche.tsx';
import { Etat } from '../../composants/Etat.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { fr } from '../../textes/francais.ts';
import { duree, jour } from '../../textes/temps.ts';
import { FICHIERS, MANQUES, autresManques, nomEtape, retoursOuverts } from '../../textes/videos.ts';

export function useAffiche() {
	const plateforme = usePlateforme();
	return (video: VideoVue) => (video.affiche === null ? null : plateforme.media(video.affiche));
}

/** Un fichier qui arrive n'est pas une erreur. */
export const genreFichier = (fichier: VideoVue['fichier']) => (fichier === 'en_ecriture' || fichier === 'dans_le_nuage' ? 'neutre' : fichier === 'aucun' ? 'manque' : 'erreur');

/** La chose à savoir d'une vidéo : son fichier d'abord, puis ses retours, puis ce qui lui manque. */
export function aSignaler(video: VideoVue): { genre: 'manque' | 'erreur' | 'neutre'; texte: string } | null {
	if (video.fichier !== 'present') return { genre: genreFichier(video.fichier), texte: FICHIERS[video.fichier].nom };
	// Avant d'être classée, rien ne lui manque.
	if (video.etape.type === 'a_trier') return null;
	if (video.retours_ouverts > 0) return { genre: 'manque', texte: retoursOuverts(video.retours_ouverts) };
	const manques = video.manque.filter(({ maintenant }) => maintenant);
	return manques.length === 0 ? null : { genre: 'manque', texte: autresManques(MANQUES[manques[0].quoi], manques.length - 1) };
}

type Props = { video: VideoVue; listes: ListeEtapes[]; /** À trier, où elle est rangée en dit plus que son étape. */ lieu?: string };

export function LigneVideo({ video, listes, lieu }: Props) {
	const affiche = useAffiche();
	const signal = aSignaler(video);
	const etape = lieu ?? nomEtape(video.etape, listes);
	return (
		<div className="ligne-video">
			<Affiche adresse={affiche(video)} petite />
			<div className="nom">
				<Infobulle texte={video.titre} siCoupe><b className="coupe">{fr(video.titre)}</b></Infobulle>
				<span className="discret coupe resume">{fr(signal?.texte ?? etape)}</span>
			</div>
			<span className="discret fin large">{video.mesures && duree(video.mesures.duree_s)}</span>
			<div className="etats" data-seul={(lieu !== undefined && signal === null) || undefined}>
				<span className="discret coupe">{fr(etape)}</span>
				<span className="coupe">{signal && <Etat {...signal} />}</span>
			</div>
			<span className="discret fin">{jour(video.modifiee_le)}</span>
		</div>
	);
}

export function CarteVideo({ video, listes, lieu }: Props) {
	const affiche = useAffiche();
	const dit = aSignaler(video)?.texte ?? lieu?.replace('…/', '') ?? nomEtape(video.etape, listes);
	return (
		<div className="carte-video">
			<Affiche adresse={affiche(video)} />
			<Infobulle texte={video.titre} siCoupe><b className="coupe">{fr(video.titre)}</b></Infobulle>
			<span className="discret coupe">{fr(dit)}</span>
		</div>
	);
}

/** Dans une colonne : l'étape est déjà dite par la colonne. */
export function CarteColonne({ video }: { video: VideoVue }) {
	const affiche = useAffiche();
	const signal = aSignaler(video);
	return (
		<div className="carte-colonne" data-video={video.id}>
			<Affiche adresse={affiche(video)} petite />
			<div>
				<Infobulle texte={video.titre} siCoupe><b className="coupe">{fr(video.titre)}</b></Infobulle>
				<span className="coupe petit">{signal ? <Etat {...signal} /> : <span className="discret">{jour(video.modifiee_le)}</span>}</span>
			</div>
		</div>
	);
}
