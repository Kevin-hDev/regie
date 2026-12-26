import { NomsReseaux } from '../../composants/Logo.tsx';
import type { PointerEvent } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { lienVideo } from '../../coquille/route.ts';
import { etatDe, type Sortie } from '../../donnees/sorties.ts';
import { direSortie } from '../../textes/calendrier.ts';
import { fr } from '../../textes/francais.ts';
import { heure } from '../../textes/temps.ts';
import { MarqueSortie } from '../sorties/MarqueSortie.tsx';
import { useAffiche } from '../videos/LigneVideo.tsx';

type Props = { sortie: Sortie; maintenant: number; /** Atteinte par Tab : seules celles du jour choisi le sont. */ auClavier: boolean; enRoute: boolean; prendre: (evenement: PointerEvent, sortie: Sortie) => void };

/** Une sortie dans une case. Un lien : un clic, ou Entrée, ouvre la vidéo sur ses sorties. */
export function Carte({ sortie, maintenant, auClavier, enRoute, prendre }: Props) {
	const affiche = useAffiche();
	const { cle, video, le, reseaux, enLigne } = sortie;
	return (
		<li onPointerDown={(evenement) => { if (!enLigne && !enRoute) prendre(evenement, sortie); }}>
			<Infobulle texte={direSortie(sortie, maintenant)}>
				<a href={lienVideo(video.id, 'sorties')} draggable={false} className="sortie" data-sortie={cle} data-fige={enLigne || undefined} aria-busy={enRoute || undefined} tabIndex={auClavier ? undefined : -1}>
					<Affiche adresse={affiche(video)} petite />
					<span>
						<b className="coupe">{fr(video.titre)}</b>
						<span className="quand"><MarqueSortie etat={etatDe(sortie, maintenant)} />{heure(le)}</span>
						<span className="reseaux discret"><NomsReseaux reseaux={reseaux} /></span>
					</span>
				</a>
			</Infobulle>
		</li>
	);
}
