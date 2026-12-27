// Les idées et les accroches gardées pour plus tard.
import { lieu } from '../../langue/dire.ts';
import { Lightbulb, Plus, Quote, Tag } from 'lucide-react';
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { useSerre } from '../../coquille/useEtroit.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { GenreIdee } from '../../plateforme/contrat/GenreIdee.ts';
import { TITRES } from '../../textes/ecrans.ts';
import * as T from '../../textes/idees.ts';
import { FeuilleIdee } from './FeuilleIdee.tsx';
import { UneIdee } from './UneIdee.tsx';
import './idees.css';

const GENRES: GenreIdee[] = ['idee', 'accroche'];

export function Idees({ parametres }: { parametres: URLSearchParams }) {
	const { donnees: toutes = [], etat, reessayer } = useLecture({ type: 'idees' });
	const { donnees: videos = [] } = useLecture({ type: 'videos' });
	const { donnees: chiffres = [] } = useLecture({ type: 'chiffres' });
	const genre: GenreIdee = parametres.get('genre') === 'accroche' ? 'accroche' : 'idee';
	// Choisie pour un genre : changer de genre la remet à « toutes ».
	const [choix, setChoix] = useState<{ genre: GenreIdee; etiquette: string } | null>(null);
	const [ajoute, setAjoute] = useState(false);
	const plus = useRef<HTMLButtonElement>(null);
	const duGenre = toutes.filter(({ idee }) => idee.note.genre === genre);
	const etiquettes = [...new Set(duGenre.flatMap(({ idee }) => idee.note.etiquettes))].sort((a, b) => a.localeCompare(b, lieu()));
	// Retirée ou renommée, l'étiquette choisie ne filtre plus rien.
	const etiquette = choix?.genre === genre && etiquettes.includes(choix.etiquette) ? choix.etiquette : null;
	const montrees = etiquette === null ? duGenre : duGenre.filter(({ idee }) => idee.note.etiquettes.includes(etiquette));
	const accroches = toutes.flatMap(({ idee }) => (idee.note.genre === 'accroche' ? [idee] : []));
	const changerGenre = (suite: GenreIdee) => { setChoix(null); noterParametres({ genre: suite }); };
	// Trop serré : la capsule et le menu écraseraient le titre et la recherche, ils descendent sous la barre d'outils.
	const serre = useSerre();
	const tri = <>
			<Capsule nom={T.GENRE} valeur={genre} quand={changerGenre} choix={GENRES.map((valeur) => ({ valeur, texte: T.GENRES[valeur], compte: toutes.filter(({ idee }) => idee.note.genre === valeur).length }))} />
			{etiquettes.length > 0 && <Menu nom={T.ETIQUETTE} icone={Tag} texte={etiquette ?? T.TOUTES_ETIQUETTES} actif={etiquette !== null} sections={[{ unSeul: true, entrees: [
				{ cle: '', texte: T.TOUTES_ETIQUETTES, coche: etiquette === null, faire: () => setChoix(null) },
				...etiquettes.map((une) => ({ cle: une, texte: une, coche: une === etiquette, faire: () => setChoix({ genre, etiquette: une }) })),
			] }]} />}
	</>;
	return (
		<Ecran titre={TITRES.idees} outils={<>
			{!serre && tri}
			<Bouton ref={plus} icone={Plus} aria-label={T.AJOUTER_UNE[genre]} onClick={() => setAjoute(true)}>{T.AJOUTER}</Bouton>
			<RechercheGlobale />
		</>}>
			{serre && <div className="tri-idees">{tri}</div>}
			<Zone etat={etat} vide={montrees.length === 0} reessayer={reessayer} siVide={<Message icone={genre === 'idee' ? Lightbulb : Quote} texte={etiquette === null ? T.VIDE[genre] : T.VIDE_ETIQUETTE} />}>
				<ul className="idees-notees" aria-label={T.GENRES[genre]}>
					{montrees.map(({ idee, videos: nees }) => <UneIdee key={idee.id} idee={idee} videos={nees.flatMap((id) => videos.find((une) => une.id === id) ?? [])} chiffres={chiffres} accroches={accroches} ajouter={() => plus.current} />)}
				</ul>
			</Zone>
			{ajoute && <FeuilleIdee genre={genre} quandFerme={() => setAjoute(false)} />}
		</Ecran>
	);
}
