// Ce que Régie a trouvé, vidéo par vidéo.
import { SearchX } from 'lucide-react';
import { Fragment } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { lien, lienVideo } from '../../coquille/route.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { TROUVAILLES_MAX } from '../../plateforme/contrat/bornes.ts';
import type { Trouvaille } from '../../plateforme/contrat/Trouvaille.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/recherche.ts';
import { VOIR_TOUTES } from '../../textes/video.ts';
import { useAffiche } from '../videos/LigneVideo.tsx';
import { morceaux } from './evidence.ts';

function Evidence({ texte, recherche }: { texte: string; recherche: string }) {
	return morceaux(fr(texte), recherche).map(({ texte: un, trouve }, rang) => (trouve ? <mark key={rang}>{un}</mark> : <Fragment key={rang}>{un}</Fragment>));
}

export function Trouvailles({ texte }: { texte: string }) {
	const { donnees: trouvees = [], etat, reessayer } = useLecture({ type: 'rechercher', texte });
	const videos = useLecture({ type: 'videos' }).donnees;
	const affiche = useAffiche();
	const groupes = new Map<string, Trouvaille[]>();
	for (const une of trouvees) groupes.set(une.video, [...(groupes.get(une.video) ?? []), une]);
	const afficheDe = (id: string) => {
		const video = videos?.find((une) => une.id === id);
		return video === undefined ? null : affiche(video);
	};
	return (
		<>
			{/* Toujours là, pour que le lecteur d'écran annonce chaque nouveau nombre. */}
			<p role="status" className={trouvees.length > 0 ? 'discret petit' : 'lu-seulement'}>{(trouvees.length > 0 || etat.confirme) && T.bilan(trouvees.length, groupes.size)}</p>
			<Zone etat={etat} vide={trouvees.length === 0} reessayer={reessayer} siVide={<Message icone={SearchX} texte={T.rienTrouve(texte)} action={<a href={lien('videos/toutes')}>{VOIR_TOUTES}</a>} />}>
				<ul className="trouvailles" aria-label={T.TROUVAILLES}>
					{[...groupes].map(([id, siennes]) => (
						<li key={id}>
							<a href={lienVideo(id)}><Affiche petite adresse={afficheDe(id)} /><b><Evidence texte={siennes[0].titre} recherche={texte} /></b></a>
							{siennes.map(({ fichier, extrait }, rang) => fichier !== null && (
								<a key={rang} className="passage" href={lienVideo(id, 'script', fichier)}>
									<span className="discret petit">{fichier.split(/[/\\]/).at(-1)}</span>
									<span><Evidence texte={extrait} recherche={texte} /></span>
								</a>
							))}
						</li>
					))}
				</ul>
				{trouvees.length >= TROUVAILLES_MAX && <p className="discret petit">{fr(T.BORNE)}</p>}
			</Zone>
		</>
	);
}
