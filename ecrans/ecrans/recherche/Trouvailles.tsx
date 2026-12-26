// Ce que Régie a trouvé : vidéo par vidéo, puis dans la bibliothèque et dans les idées.
import { SearchX } from 'lucide-react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { lien, lienInstant, lienVideo } from '../../coquille/route.ts';
import { choisirDossier, useDossier } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { TROUVAILLES_MAX } from '../../plateforme/contrat/bornes.ts';
import type { Trouvaille } from '../../plateforme/contrat/Trouvaille.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/recherche.ts';
import { horloge } from '../../textes/temps.ts';
import { VOIR_TOUTES } from '../../textes/video.ts';
import { useAffiche } from '../videos/LigneVideo.tsx';
import { Evidence, UnElement, UneIdeeTrouvee } from './LignesTrouvees.tsx';

type Trouve<T extends Trouvaille['type']> = Extract<Trouvaille, { type: T }>;

export function Trouvailles({ texte }: { texte: string }) {
	const { donnees: partout = [], etat, reessayer } = useLecture({ type: 'rechercher', texte });
	const videos = useLecture({ type: 'videos' }).donnees;
	const dossier = useDossier();
	const ailleurs = (une: Trouvaille) => (une.type === 'video' || une.type === 'parole') && dossier !== null && (videos?.find(({ id }) => id === une.video)?.source ?? dossier.id) !== dossier.id;
	const trouvees = partout.filter((une) => !ailleurs(une));
	const affiche = useAffiche();
	const plateforme = usePlateforme();
	const groupes = new Map<string, Trouve<'video' | 'parole'>[]>();
	for (const une of trouvees) if (une.type === 'video' || une.type === 'parole') groupes.set(une.video, [...(groupes.get(une.video) ?? []), une]);
	const elements = trouvees.filter((une) => une.type === 'element');
	const idees = trouvees.filter((une) => une.type === 'idee');
	// Seules les images ont une vignette : sans elles, rien à demander.
	const images = useLecture({ type: 'bibliotheque' }, { actif: elements.some(({ rayon }) => rayon === 'image') }).donnees;
	const vignetteDe = (id: string) => {
		const vignette = images?.find((une) => une.id === id)?.vignette;
		return vignette == null ? null : plateforme.media(vignette);
	};
	const afficheDe = (id: string) => {
		const video = videos?.find((une) => une.id === id);
		return video === undefined ? null : affiche(video);
	};
	return (
		<>
			{/* Toujours là, pour que le lecteur d'écran annonce chaque nouveau nombre. */}
			<p role="status" className={trouvees.length > 0 ? 'discret petit' : 'lu-seulement'}>{(trouvees.length > 0 || etat.confirme) && T.bilan(trouvees.length, groupes.size, elements.length > 0, idees.length > 0)}</p>
			{trouvees.length < partout.length && <Bouton genre="lien" className="ailleurs" onClick={() => choisirDossier(null)}>{T.autresDossiers(partout.length - trouvees.length)}</Bouton>}
			<Zone etat={etat} vide={trouvees.length === 0} reessayer={reessayer} siVide={<Message icone={SearchX} texte={T.rienTrouve(texte)} action={<a href={lien('videos/toutes')}>{VOIR_TOUTES}</a>} />}>
				<ul className="trouvailles" aria-label={T.TROUVAILLES}>
					{[...groupes].map(([id, siennes]) => (
						<li key={id}>
							<a href={lienVideo(id)}><Affiche petite adresse={afficheDe(id)} /><b><Evidence texte={siennes[0].titre} recherche={texte} /></b></a>
							{siennes.map((une, rang) => (une.type === 'parole' || une.fichier !== null) && (
								<a key={rang} className="passage" href={une.type === 'parole' ? lienInstant(id, une.instant_s, 'paroles') : lienVideo(id, 'script', une.fichier!)}>
									<span className="discret petit">{une.type === 'parole' ? T.ditA(horloge(une.instant_s)) : une.fichier!.split(/[/\\]/).at(-1)}</span>
									<span><Evidence texte={une.extrait} recherche={texte} /></span>
								</a>
							))}
						</li>
					))}
					{elements.map((une) => <UnElement key={une.element} trouve={une} vignette={vignetteDe(une.element)} recherche={texte} />)}
					{idees.map((une) => <UneIdeeTrouvee key={une.idee} trouve={une} recherche={texte} />)}
				</ul>
			</Zone>
			{partout.length >= TROUVAILLES_MAX && <p className="discret petit">{fr(T.BORNE)}</p>}
		</>
	);
}
