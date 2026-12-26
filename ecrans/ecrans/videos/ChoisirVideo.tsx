// La fenêtre où choisir une vidéo parmi toutes, avec sa recherche.
import { useMemo, useState } from 'react';
import { Recherche } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useVideos } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { RECHERCHER, VIDE, VIDE_FILTRE } from '../../textes/videos.ts';
import { filtrer, lireFiltres } from './filtres.ts';
import { LigneVideo } from './LigneVideo.tsx';
import '../sorties/sorties.css';
import './videos.css';

const RANGS: Record<VideoVue['etape']['type'], number> = { en_cours: 0, a_trier: 1, publiee: 2, abandonnee: 3 };

type Props = { titre: string; nom: string; /** Ce qui est tapé survit à la fermeture, pour qui revient choisir. */ motsGardes?: { current: string }; quandChoisie: (video: VideoVue) => void; quandFerme: () => void };

export function ChoisirVideo({ titre, nom, motsGardes, quandChoisie, quandFerme }: Props) {
	const [mots, setMots] = useState(motsGardes?.current ?? '');
	const [vue, setVue] = useState<string | null>(null);
	const { donnees: videos, etat, reessayer } = useVideos();
	const listes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.listes ?? [];
	// Celles qui se préparent d'abord : ce sont elles qui vont sortir.
	const trouvees = useMemo(() => filtrer(videos ?? [], () => true, { ...lireFiltres(new URLSearchParams()), mots }).sort((a, b) => RANGS[a.etape.type] - RANGS[b.etape.type]), [videos, mots]);
	const chercher = (suite: string) => { if (motsGardes) motsGardes.current = suite; setMots(suite); };
	const choisir = (id: string) => { const video = trouvees.find((une) => une.id === id); if (video) quandChoisie(video); };
	return (
		<Feuille titre={titre} quandFerme={quandFerme}>
			<div className="choix-video">
				<Recherche nom={RECHERCHER} valeur={mots} quand={chercher} />
				<Zone etat={etat} vide={trouvees.length === 0} siVide={mots === '' ? VIDE.toutes : VIDE_FILTRE} reessayer={reessayer}>
					<Liste nom={nom} defile elements={trouvees} cle={({ id }) => id} choisi={trouvees.some(({ id }) => id === vue) ? vue : (trouvees[0]?.id ?? null)} quandChoisi={setVue} quandOuvrir={choisir} ouvrirAuClic
						rendu={(une) => <LigneVideo video={une} listes={listes} />} />
				</Zone>
			</div>
		</Feuille>
	);
}
