import { NomsReseaux } from '../../composants/Logo.tsx';
import { Affiche } from '../../composants/Affiche.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { etatDe, type Sortie } from '../../donnees/sorties.ts';
import { fr } from '../../textes/francais.ts';
import { moment } from '../../textes/temps.ts';
import { useAffiche } from '../videos/LigneVideo.tsx';
import { MarqueSortie } from './MarqueSortie.tsx';

/** Une sortie dans une liste : la vidéo, ses réseaux, son moment. */
export function LigneSortie({ sortie, maintenant }: { sortie: Sortie; maintenant: number }) {
	const affiche = useAffiche();
	const { video, le, reseaux } = sortie;
	return (
		<div className="ligne-sortie">
			<Affiche adresse={affiche(video)} petite />
			<Infobulle texte={video.titre} siCoupe><b className="coupe">{fr(video.titre)}</b></Infobulle>
			<span className="reseaux discret coupe"><NomsReseaux reseaux={reseaux} /></span>
			<span className="quand"><MarqueSortie etat={etatDe(sortie, maintenant)} />{fr(moment(le, maintenant))}</span>
		</div>
	);
}
