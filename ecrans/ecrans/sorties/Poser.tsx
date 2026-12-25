// Poser une vidéo au calendrier : laquelle, puis quand et où.
import { useMemo, useState } from 'react';
import { Recherche } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import type { Jour } from '../../textes/jours.ts';
import * as T from '../../textes/sorties.ts';
import { RECHERCHER, VIDE, VIDE_FILTRE } from '../../textes/videos.ts';
import { filtrer, lireFiltres } from '../videos/filtres.ts';
import { LigneVideo } from '../videos/LigneVideo.tsx';
import '../videos/videos.css';
import { Planifier } from './Planifier.tsx';
import './sorties.css';

const RANGS: Record<VideoVue['etape']['type'], number> = { en_cours: 0, a_trier: 1, publiee: 2, abandonnee: 3 };

export function Poser({ jour, quandFerme }: { jour?: Jour; quandFerme: () => void }) {
	const [video, setVideo] = useState<VideoVue | null>(null);
	const [mots, setMots] = useState('');
	const [vue, setVue] = useState<string | null>(null);
	const { donnees: videos, etat, reessayer } = useLecture({ type: 'videos' });
	const listes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.listes ?? [];
	// Celles qui se préparent d'abord : ce sont elles qui vont sortir.
	const trouvees = useMemo(() => filtrer(videos ?? [], ['toutes'], { ...lireFiltres(new URLSearchParams()), mots }).sort((a, b) => RANGS[a.etape.type] - RANGS[b.etape.type]), [videos, mots]);
	if (video !== null) return <Planifier video={video} jour={jour} changerVideo={() => setVideo(null)} quandFerme={quandFerme} />;
	const choisir = (id: string) => setVideo(trouvees.find((une) => une.id === id) ?? null);
	return (
		<Feuille titre={T.CHOISIR_VIDEO} quandFerme={quandFerme}>
			<div className="choix-video">
				<Recherche nom={RECHERCHER} valeur={mots} quand={setMots} />
				<Zone etat={etat} vide={trouvees.length === 0} siVide={mots === '' ? VIDE.toutes : VIDE_FILTRE} reessayer={reessayer}>
					<Liste nom={T.VIDEOS_A_POSER} defile elements={trouvees} cle={({ id }) => id} choisi={trouvees.some(({ id }) => id === vue) ? vue : (trouvees[0]?.id ?? null)} quandChoisi={setVue} quandOuvrir={choisir} ouvrirAuClic
						rendu={(une) => <LigneVideo video={une} listes={listes} />} />
				</Zone>
			</div>
		</Feuille>
	);
}
