import { Affiche } from '../../composants/Affiche.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { lienVideo } from '../../coquille/route.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { fr } from '../../textes/francais.ts';
import { nomEtape } from '../../textes/videos.ts';
import { useAffiche } from '../videos/LigneVideo.tsx';
import { ceQuiManque } from './choix.ts';

/** Des affiches qui défilent de côté, avec ce qui manque à chacune, ou son étape quand rien ne lui manque. */
export function Bande({ nom, videos, listes }: { nom: string; videos: VideoVue[]; listes: ListeEtapes[] }) {
	const affiche = useAffiche();
	return (
		<ul className="bande" aria-label={fr(nom)}>
			{videos.map((video) => {
				const manques = ceQuiManque(video);
				return (
					<li key={video.id}>
						<a href={lienVideo(video.id)}>
							<Affiche adresse={affiche(video)} />
							<Infobulle texte={video.titre} siCoupe><b className="coupe">{fr(video.titre)}</b></Infobulle>
							{(manques.length > 0 ? manques : [nomEtape(video.etape, listes)]).map((texte) => <span key={texte} className="discret">{fr(texte)}</span>)}
						</a>
					</li>
				);
			})}
		</ul>
	);
}
