// Ce qu'on réclame à la personne pour cet élément, et si c'est réglé.
import { Logo } from '../../composants/Logo.tsx';
import { CircleCheck, Plus, RotateCcw, X } from 'lucide-react';
import { useId, useRef, useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Etat } from '../../composants/Etat.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { lienVideo } from '../../coquille/route.ts';
import { virgules } from '../../langue/ponctuation.ts';
import { RETOUR_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { ElementDetail } from '../../plateforme/contrat/ElementDetail.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Reclamation } from '../../plateforme/contrat/Reclamation.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoLiee } from '../../plateforme/contrat/VideoLiee.ts';
import * as T from '../../textes/bibliotheque.ts';
import { RESEAUX, fr } from '../../textes/francais.ts';
import { jour } from '../../textes/temps.ts';
import { useGeste } from './geste.ts';

function NouvelleReclamation({ element, videos, quandFerme }: { element: Id; videos: VideoLiee[]; quandFerme: () => void }) {
	const { agir, faire, enCours } = useGeste(element);
	const [texte, setTexte] = useState('');
	const [reseau, setReseau] = useState<Reseau | null>(null);
	const [video, setVideo] = useState<Id | null>(null);
	const [vide, setVide] = useState(false);
	const noter = async () => {
		if (texte.trim() === '') return setVide(true);
		if (await faire(() => agir({ type: 'ajouter_reclamation', element, texte: texte.trim(), video, reseau }), T.RECLAMATION_NOTEE)) quandFerme();
	};
	const aucun = (choisi: unknown, faireRien: () => void) => ({ cle: 'aucun', texte: T.PAS_PRECISE, coche: choisi === null, faire: faireRien });
	return (
		<Feuille titre={T.NOTER_RECLAMATION} quandFerme={quandFerme} actions={<Bouton genre="fort" enCours={enCours} onClick={() => void noter()}>{T.NOTER}</Bouton>}>
			<Champ nom={T.RECLAMATION_TEXTE} valeur={texte} quand={(ecrit) => { setTexte(ecrit); setVide(false); }} lignes={4} max={RETOUR_CARACTERES} exemple={T.RECLAMATION_EXEMPLE} erreur={vide ? T.RECLAMATION_VIDE : null} fige={enCours} />
			<dl className="fiche-lue">
				<dt>{T.RECLAMATION_RESEAU}</dt>
				<dd><Menu nom={T.RECLAMATION_RESEAU} texte={reseau === null ? T.PAS_PRECISE : RESEAUX[reseau]} avant={reseau && <Logo de={reseau} />} sections={[{ unSeul: true, entrees: [aucun(reseau, () => setReseau(null)), ...(Object.keys(RESEAUX) as Reseau[]).map((cle) => ({ cle, texte: RESEAUX[cle], avant: <Logo de={cle} />, coche: cle === reseau, faire: () => setReseau(cle) }))] }]} /></dd>
				{videos.length > 0 && (
					<>
						<dt>{T.RECLAMATION_VIDEO}</dt>
						<dd><Menu nom={T.RECLAMATION_VIDEO} texte={videos.find(({ id }) => id === video)?.titre ?? T.PAS_PRECISE} sections={[{ unSeul: true, entrees: [aucun(video, () => setVideo(null)), ...videos.map(({ id, titre }) => ({ cle: id, texte: titre, coche: id === video, faire: () => setVideo(id) }))] }]} /></dd>
					</>
				)}
			</dl>
		</Feuille>
	);
}

function Ligne({ element, reclamation: { id, texte, video, reseau, reglee, cree_le }, videos, apres }: { element: Id; reclamation: Reclamation; videos: VideoLiee[]; apres: () => HTMLElement | null }) {
	const { agir, faire, enCours } = useGeste(element);
	const concernee = videos.find((une) => une.id === video);
	const retirer = async (ligne: Element) => {
		const rendre = garderClavier(ligne, [...chezLesVoisines(ligne, 'button'), apres()]);
		if (await faire(() => agir({ type: 'retirer_reclamation', element, reclamation: id }), T.RECLAMATION_RETIREE)) requestAnimationFrame(rendre);
	};
	return (
		<li>
			<div>
				<Etat genre={reglee ? 'fait' : 'manque'} texte={T.reglee(reglee)} />
				<p className="texte-libre">{texte}</p>
				<p className="discret petit">{reseau && <Logo de={reseau} />}{fr(virgules([reseau && RESEAUX[reseau], jour(cree_le)]))}</p>
				{concernee && <a className="petit" href={lienVideo(concernee.id)}>{fr(concernee.titre)}</a>}
			</div>
			<BoutonIcone icone={reglee ? RotateCcw : CircleCheck} nom={reglee ? T.ROUVRIR : T.REGLER} aria-busy={enCours || undefined} onClick={() => void faire(() => agir({ type: 'regler_reclamation', element, reclamation: id, reglee: !reglee }), T.changee(!reglee))} />
			<BoutonIcone icone={X} nom={T.RETIRER_RECLAMATION} onClick={({ currentTarget }) => void retirer(currentTarget.closest('li')!)} />
		</li>
	);
}

export function Reclamations({ detail: { element: { id: element, reclamations }, videos } }: { detail: ElementDetail }) {
	const id = useId();
	const plus = useRef<HTMLButtonElement>(null);
	const [ecrit, setEcrit] = useState(false);
	return (
		<section aria-labelledby={id}>
			<h3 id={id}>{fr(T.RECLAMATIONS)}</h3>
			{reclamations.length === 0 ? <p className="discret">{T.SANS_RECLAMATION}</p> : (
				<ul className="pieces-jointes">{reclamations.map((reclamation) => <Ligne key={reclamation.id} element={element} reclamation={reclamation} videos={videos} apres={() => plus.current} />)}</ul>
			)}
			<div className="gestes"><Bouton ref={plus} icone={Plus} onClick={() => setEcrit(true)}>{T.NOTER_RECLAMATION}</Bouton></div>
			{ecrit && <NouvelleReclamation element={element} videos={videos} quandFerme={() => setEcrit(false)} />}
		</section>
	);
}
