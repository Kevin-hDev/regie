// Une idée ou une accroche : sa phrase, ses notes, les vidéos qui en viennent, et ce qu'on peut en faire.
import { Ellipsis } from 'lucide-react';
import { useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Menu, type Entree } from '../../composants/Menu.tsx';
import { lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Idee } from '../../plateforme/contrat/Idee.ts';
import type { LigneChiffres } from '../../plateforme/contrat/LigneChiffres.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/idees.ts';
import { NouvelleVideo } from '../videos/NouvelleVideo.tsx';
import { FeuilleIdee } from './FeuilleIdee.tsx';
import { Rattacher, useRattacher } from './Rattacher.tsx';

type Props = { idee: Idee; /** Celles qui viennent d'elle et sont encore là. */ videos: VideoVue[]; chiffres: LigneChiffres[]; accroches: Idee[]; /** Où va le clavier quand la dernière s'en va. */ ajouter: () => HTMLElement | null };

export function UneIdee({ idee, videos, chiffres, accroches, ajouter }: Props) {
	const { id, note: { genre, phrase, notes, etiquettes, lien } } = idee;
	const ligne = useRef<HTMLLIElement>(null);
	const [feuille, setFeuille] = useState<'modifier' | 'video' | 'rattacher' | null>(null);
	const fermer = () => setFeuille(null);
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const rattacher = useRattacher(idee);
	const direLErreur = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const retirer = () => {
		const rendre = garderClavier(ligne.current!, [...chezLesVoisines(ligne.current!, '.bouton-menu'), ajouter()]);
		void agir({ type: 'retirer_idees', idees: [id] }).then((fait) => { direAvecAnnuler(T.RETIREE[genre], fait); rendre(); }, direLErreur);
	};
	const premieres: Entree[] = [
		{ cle: 'video', texte: T.EN_FAIRE_UNE_VIDEO, faire: () => setFeuille('video') },
		{ cle: 'rattacher', texte: T.RATTACHER, faire: () => setFeuille('rattacher') },
	];
	if (lien !== '') premieres.push({ cle: 'lien', texte: T.ouvrirLeLien(lien), faire: () => void plateforme.ouvrirLien(lien).catch(direLErreur) });
	const sections = [
		{ entrees: premieres },
		{ entrees: [{ cle: 'modifier', texte: T.MODIFIER_COURT, faire: () => setFeuille('modifier') }, { cle: 'retirer', texte: T.RETIRER, faire: retirer }] },
		...(videos.length > 0 ? [{ titre: T.DETACHER, entrees: videos.map((video) => ({ cle: video.id, texte: video.titre, faire: () => void rattacher(video.id, false) })) }] : []),
	];
	return (
		<li ref={ligne}>
			<div className="idee-notee">
				<p className="phrase texte-libre">{phrase}</p>
				{notes !== '' && <p className="notes texte-libre discret petit">{notes}</p>}
				{etiquettes.length > 0 && <p className="discret petit">{etiquettes.join(' · ')}</p>}
				{videos.map((video) => {
					const vues = chiffres.flatMap(({ video: la, reseau, chiffres: { vues: vus } }) => (la === video.id && vus !== null ? [T.vuesSur(vus, reseau)] : []));
					return (
						<p key={video.id} className="petit">
							<a href={lienVideo(video.id)}>{fr(video.titre)}</a>
							{vues.map((texte) => <span key={texte} className="discret">{' · '}{texte}</span>)}
						</p>
					);
				})}
			</div>
			<Menu nom={T.actions(phrase)} icone={Ellipsis} sections={sections} />
			{feuille === 'modifier' && <FeuilleIdee idee={idee} genre={genre} quandFerme={fermer} />}
			{feuille === 'video' && <NouvelleVideo idee={idee} accroches={accroches} quandFerme={fermer} />}
			{feuille === 'rattacher' && <Rattacher idee={idee} quandFerme={fermer} />}
		</li>
	);
}
