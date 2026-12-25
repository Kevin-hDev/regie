import { Groupe } from '../../composants/Groupe.tsx';
import { lien, lienVideo } from '../../coquille/route.ts';
import { estAClasser, type Sortie } from '../../donnees/sorties.ts';
import { TOUT_VOIR } from '../../textes/accueil.ts';
import { AClasser } from '../sorties/AClasser.tsx';
import { LigneSortie } from '../sorties/LigneSortie.tsx';

type Props = { nom: string; memoire: string; resume?: string; sorties: Sortie[]; maintenant: number };

/** Des sorties à venir, ou passées. Rien à montrer : le groupe n'apparaît pas. */
export function GroupeSorties({ nom, memoire, resume, sorties, maintenant }: Props) {
	if (sorties.length === 0) return null;
	return (
		<Groupe nom={nom} memoire={memoire} resume={resume} action={<a className="tout-voir" href={lien('calendrier')}>{TOUT_VOIR}</a>}>
			<ul className="dernieres" aria-label={nom}>
				{sorties.map((sortie, rang) => (
					<li key={sortie.cle}>
						<a href={lienVideo(sortie.video.id, 'sorties')}><LigneSortie sortie={sortie} maintenant={maintenant} /></a>
						{estAClasser(sortie.video) && sorties.findIndex(({ video }) => video.id === sortie.video.id) === rang && <AClasser video={sortie.video} bref />}
					</li>
				))}
			</ul>
		</Groupe>
	);
}
