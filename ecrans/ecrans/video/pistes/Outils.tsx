// La barre au-dessus des pistes : annuler, rétablir, l'historique, puis couper, dupliquer, supprimer, et agrandir à droite.
import { Copy, History, Redo2, Scissors, Trash2, Undo2, ZoomIn, ZoomOut, type LucideIcon } from 'lucide-react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import * as H from '../../../textes/historique.ts';
import * as T from '../../../textes/musique.ts';
import { avecCommande, SUPPR } from '../../../textes/raccourcis.ts';

export const ZOOM_MAX = 8;
export type GestesMontage = { couper: () => void; dupliquer: () => void; supprimer: () => void };
type Props = {
	aller: (sens: 'annuler' | 'retablir') => void; ouvrirHistorique: () => void; gestes: GestesMontage; choisi: boolean;
	zoom: number; /** null : aucune piste à agrandir. */ agrandir: ((zoom: number) => void) | null;
};
type Outil = { icone: LucideIcon; nom: string; touche?: string; /** Pourquoi il ne sert à rien en ce moment. */ raison: string | null; faire: () => void };

/** Impossible, il reste à sa place et son nom dit pourquoi : disparu, on le chercherait. */
export const Outil = ({ icone, nom, touche, raison, faire }: Outil) =>
	<BoutonIcone icone={icone} nom={raison === null ? nom : T.impossible(nom, raison)} touche={raison === null ? touche : undefined} aria-disabled={raison !== null || undefined} onClick={raison === null ? faire : undefined} />;

export function Outils({ aller, ouvrirHistorique, gestes, choisi, zoom, agrandir }: Props) {
	const surUn = choisi ? null : T.CHOISIR_DABORD;
	const vers = (suivant: number) => agrandir?.(suivant);
	return (
		<div className="outils-pistes" role="toolbar" aria-label={T.OUTILS}>
			<Outil icone={Undo2} nom={H.ANNULER} touche={avecCommande('Z')} raison={null} faire={() => aller('annuler')} />
			<Outil icone={Redo2} nom={H.RETABLIR} touche={avecCommande('Z', true)} raison={null} faire={() => aller('retablir')} />
			<Outil icone={History} nom={H.HISTORIQUE} raison={null} faire={ouvrirHistorique} />
			<i className="separe" aria-hidden />
			<Outil icone={Scissors} nom={T.COUPER} touche="C" raison={surUn} faire={gestes.couper} />
			<Outil icone={Copy} nom={T.DUPLIQUER} raison={surUn} faire={gestes.dupliquer} />
			<Outil icone={Trash2} nom={T.SUPPRIMER} touche={SUPPR} raison={surUn} faire={gestes.supprimer} />
			<span className="loupe">
				<Outil icone={ZoomOut} nom={T.REDUIRE} touche={avecCommande('−')} raison={agrandir === null ? T.RIEN_A_AGRANDIR : zoom === 1 ? T.DEJA_TOUT : null} faire={() => vers(Math.max(1, zoom / 2))} />
				<Outil icone={ZoomIn} nom={T.AGRANDIR} touche={avecCommande('+')} raison={agrandir === null ? T.RIEN_A_AGRANDIR : zoom === ZOOM_MAX ? T.DEJA_GRAND : null} faire={() => vers(Math.min(ZOOM_MAX, zoom * 2))} />
			</span>
		</div>
	);
}
