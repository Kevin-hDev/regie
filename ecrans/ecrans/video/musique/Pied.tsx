// Le bas du volet Musique, toujours en vue : ce qu'il faut savoir, l'état de la pose, et de quoi poser.
import { TriangleAlert } from 'lucide-react';
import type { MouseEvent } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { garderClavier } from '../../../composants/clavier.ts';
import { Infobulle } from '../../../composants/Infobulle.tsx';
import { Progres } from '../../../composants/Progres.tsx';
import type { EtatMelange } from '../../../son/useMelange.ts';
import { ARRETER } from '../../../textes/video.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/musique.ts';
import type { ASavoir } from './avant.ts';
import type { MusiqueVideo } from './useMusique.ts';
import type { PoseVideo } from './usePose.ts';

/** De la vue au-dessus : « Retour », ou le premier choix de la liste. Le clavier y va quand ce qui l'avait s'en va. */
export const PREMIER_BOUTON = '.vue-musique button';

type Props = { musique: MusiqueVideo; pose: PoseVideo; savoir: ASavoir[]; /** null : c'est déjà ce que le volet montre, ou il laisse la place aux réglages. */ voirSavoir: (() => void) | null; /** Le volet montre les réglages d'un morceau : seul ce qui bouge ou rate se dit encore. */ bref: boolean; etatMelange: EtatMelange; reessayer: () => void };

export function Pied({ musique, pose, savoir, voirSavoir, bref, etatMelange, reessayer }: Props) {
	const { choix, pistes, vue } = musique;
	const aPoser = choix === 'ici' && pistes.length > 0;
	const { etat } = pose;
	const empeche = savoir.find((un) => un.empeche)?.empeche ?? (vue.pose === 'a_jour' ? T.DEJA_A_JOUR : null);
	const poser = vue.pose === 'jamais' ? T.POSER : T.REPOSER;
	const autres = savoir.length - 1;
	const toutEffacer = ({ currentTarget }: MouseEvent) => {
		const suivre = garderClavier(currentTarget, [document.querySelector<HTMLElement>(PREMIER_BOUTON)]);
		musique.faire('retirer', () => ({ pistes: [], choisi: null }), T.TOUT_EFFACE);
		requestAnimationFrame(suivre);
	};
	return (
		<footer className="pied-musique">
			{voirSavoir !== null && (savoir.length > 0 || vue.credits.length > 0) && (
				<button type="button" className="vers-savoir" onClick={voirSavoir}>
					{savoir.length > 0 && <TriangleAlert className="icone petite" aria-hidden />}
					<span>{fr(savoir.length > 0 ? savoir[0].texte : T.CREDITS)}{autres > 0 && <> <span className="lien">{T.etAutres(autres)}</span></>}</span>
				</button>
			)}
			{aPoser && etatMelange === 'panne' && <p>{T.PANNE} <button type="button" className="lien" onClick={reessayer}>{T.REESSAYER}</button></p>}
			{aPoser && etatMelange === 'lit' && <p className="discret">{T.CHARGE}</p>}
			{aPoser && vue.depart === null && <p>{fr(T.SANS_DEPART)}</p>}
			{aPoser && vue.depart !== null && (
				<div role="status">
					{pose.erreur !== null && <p className="souci">{fr(pose.erreur)}</p>}
					{etat?.type === 'echec' && <p className="souci">{fr(etat.message)}</p>}
					{etat?.type === 'arrete' && <p>{fr(T.POSE_ARRETEE)}</p>}
					{pose.enRoute ? <p>{fr(etat?.type === 'en_cours' ? T.poseEnCours(etat.part) : T.ATTENTE_POSE)}</p> : !bref && <p className="discret">{fr(T.ETATS_POSE[vue.pose])}</p>}
					{pose.enRoute && etat?.type === 'en_cours' && <Progres nom={T.POSER} part={etat.part} />}
				</div>
			)}
			{aPoser && (
				<div className="boutons">
					<Bouton onClick={toutEffacer}>{T.TOUT_EFFACER}</Bouton>
					{vue.depart !== null && (pose.enRoute
						? <Bouton onClick={pose.arreter}>{ARRETER}</Bouton>
						: empeche === null ? <Bouton genre="fort" onClick={pose.poser}>{poser}</Bouton> : <Infobulle texte={T.impossible(poser, empeche)}><Bouton genre="fort" aria-disabled aria-label={fr(T.impossible(poser, empeche))}>{poser}</Bouton></Infobulle>)}
				</div>
			)}
		</footer>
	);
}
